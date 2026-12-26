@echo off
rem Headless: GAME-15's scripted runs: bolero (forest-medallion), bolero-warp, fire-temple and
rem fire-darunia (fire-temple), fire-hammer and fire-boss (fire-hammer), fire-medallion
rem (fire-boss-beaten). (--child: the save the presets start from; they make Link an adult.) Writes
rem the traces and screenshots to out\run\.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot_sandbox || exit /b 1
if not exist out\run mkdir out\run
"%BIN%\oot_sandbox.exe" --entrance ENTR_DEATH_MOUNTAIN_CRATER_0 --child --preset forest-medallion --script bolero ^
    --trace out\run\bolero.json --screenshot out\run\bolero.png --shots-at 170,420,700,1300 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_HYRULE_FIELD_7 --child --preset fire-temple --script bolero-warp ^
    --trace out\run\bolero-warp.json --screenshot out\run\bolero-warp.png --shots-at 120,240 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_DEATH_MOUNTAIN_CRATER_2 --child --preset fire-temple --script fire-temple ^
    --trace out\run\fire-temple.json --screenshot out\run\fire-temple.png --shots-at 60 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FIRE_TEMPLE_0 --child --preset fire-temple --script fire-darunia ^
    --trace out\run\fire-darunia.json --screenshot out\run\fire-darunia.png --shots-at 120 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FIRE_TEMPLE_0 --child --preset fire-hammer --script fire-hammer ^
    --trace out\run\fire-hammer.json --screenshot out\run\fire-hammer.png --shots-at 47,60 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FIRE_TEMPLE_BOSS_0 --child --preset fire-hammer --script fire-boss ^
    --trace out\run\fire-boss.json --screenshot out\run\fire-boss.png --shots-at 250,600 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FIRE_TEMPLE_BOSS_0 --child --preset fire-boss-beaten --script fire-medallion ^
    --trace out\run\fire-medallion.json --screenshot out\run\fire-medallion.png --shots-at 900,1100,1300,2000 %*
exit /b %errorlevel%
