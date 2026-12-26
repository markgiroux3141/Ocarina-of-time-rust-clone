@echo off
rem Headless: GAME-19's scripted runs: light-arrows (spirit-medallion, in the Temple of Time) and ending (ganon,
rem from the Chamber of the Sages after him to The End). (--child: the save the presets start from; they make
rem Link an adult.) Writes the traces and screenshots to out\run\.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot_sandbox || exit /b 1
if not exist out\run mkdir out\run
"%BIN%\oot_sandbox.exe" --entrance ENTR_TEMPLE_OF_TIME_0 --child --preset spirit-medallion --script light-arrows ^
    --trace out\run\light-arrows.json --screenshot out\run\light-arrows.png --shots-at 1500,6000,6600,7300 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_CHAMBER_OF_THE_SAGES_0 --child --preset ganon --cutscene 0xFFF2 --script ending ^
    --trace out\run\ending.json --screenshot out\run\ending.png --shots-at 1500,2600,4600,8000,11980 %*
exit /b %errorlevel%
