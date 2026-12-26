@echo off
rem Headless: GAME-16's scripted runs: serenade (ice-cavern), serenade-warp, water-ruto and
rem water-level (water-temple), water-boss (water-longshot), water-medallion (water-boss-beaten).
rem (--child: the save the presets start from; they make Link an adult.) Writes the traces and
rem screenshots to out\run\.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot_sandbox || exit /b 1
if not exist out\run mkdir out\run
"%BIN%\oot_sandbox.exe" --entrance ENTR_ICE_CAVERN_0 --child --preset ice-cavern --script serenade ^
    --trace out\run\serenade.json --screenshot out\run\serenade.png --shots-at 700,1100,1749,2100 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_HYRULE_FIELD_7 --child --preset water-temple --script serenade-warp ^
    --trace out\run\serenade-warp.json --screenshot out\run\serenade-warp.png --shots-at 120,240 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_WATER_TEMPLE_0 --child --preset water-temple --script water-ruto ^
    --trace out\run\water-ruto.json --screenshot out\run\water-ruto.png --shots-at 300,500,800 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_WATER_TEMPLE_0 --child --preset water-temple --script water-level ^
    --trace out\run\water-level.json --screenshot out\run\water-level.png --shots-at 150,200 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_WATER_TEMPLE_BOSS_0 --child --preset water-longshot --script water-boss ^
    --trace out\run\water-boss.json --screenshot out\run\water-boss.png --shots-at 150,350,550,700 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_WATER_TEMPLE_BOSS_0 --child --preset water-boss-beaten --script water-medallion ^
    --trace out\run\water-medallion.json --screenshot out\run\water-medallion.png --shots-at 300,1000,2000,2700,3200 %*
exit /b %errorlevel%
