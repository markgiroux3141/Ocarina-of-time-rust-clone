@echo off
rem Headless: GAME-18's scripted runs: gerudo-capture (gerudo-valley), requiem (gerudo-card), requiem-warp
rem (spirit-temple), nabooru-captured (spirit-child), spirit-boss (spirit-mirror), spirit-medallion
rem (spirit-boss-beaten). (--child: the save the presets start from; they make Link an adult.) Writes the
rem traces and screenshots to out\run\.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot_sandbox || exit /b 1
if not exist out\run mkdir out\run
"%BIN%\oot_sandbox.exe" --entrance ENTR_GERUDOS_FORTRESS_17 --child --preset gerudo-valley --script gerudo-capture ^
    --trace out\run\gerudo-capture.json --screenshot out\run\gerudo-capture.png --shots-at 60 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_DESERT_COLOSSUS_1 --child --preset gerudo-card --script requiem ^
    --trace out\run\requiem.json --screenshot out\run\requiem.png --shots-at 1000 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_HYRULE_FIELD_7 --child --preset spirit-temple --script requiem-warp ^
    --trace out\run\requiem-warp.json --screenshot out\run\requiem-warp.png --shots-at 200 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_DESERT_COLOSSUS_2 --child --preset spirit-child --script nabooru-captured ^
    --trace out\run\nabooru-captured.json --screenshot out\run\nabooru-captured.png --shots-at 473,900 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_SPIRIT_TEMPLE_BOSS_2 --child --preset spirit-mirror --script spirit-boss ^
    --trace out\run\spirit-boss.json --screenshot out\run\spirit-boss.png --shots-at 900 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_SPIRIT_TEMPLE_BOSS_2 --child --preset spirit-boss-beaten --script spirit-medallion ^
    --trace out\run\spirit-medallion.json --screenshot out\run\spirit-medallion.png --shots-at 1000,1500 %*
exit /b %errorlevel%
