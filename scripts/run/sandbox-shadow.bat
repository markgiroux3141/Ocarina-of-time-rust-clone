@echo off
rem Headless: GAME-17's scripted runs: nocturne (nocturne), nocturne-warp (shadow-temple), shadow-boss
rem (shadow-hover), shadow-medallion (shadow-boss-beaten). (--child: the save the presets start from; they
rem make Link an adult.) Writes the traces and screenshots to out\run\.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot_sandbox || exit /b 1
if not exist out\run mkdir out\run
"%BIN%\oot_sandbox.exe" --entrance ENTR_KAKARIKO_VILLAGE_0 --child --preset nocturne --script nocturne ^
    --trace out\run\nocturne.json --screenshot out\run\nocturne.png --shots-at 290,870,1440,1740,2400 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_HYRULE_FIELD_7 --child --preset shadow-temple --script nocturne-warp ^
    --trace out\run\nocturne-warp.json --screenshot out\run\nocturne-warp.png --shots-at 200 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_SHADOW_TEMPLE_BOSS_0 --child --preset shadow-hover --script shadow-boss ^
    --trace out\run\shadow-boss.json --screenshot out\run\shadow-boss.png --shots-at 300,500 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_SHADOW_TEMPLE_BOSS_0 --child --preset shadow-boss-beaten --script shadow-medallion ^
    --trace out\run\shadow-medallion.json --screenshot out\run\shadow-medallion.png --shots-at 300,700,1800 %*
exit /b %errorlevel%
