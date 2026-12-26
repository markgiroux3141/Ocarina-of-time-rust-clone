@echo off
rem Headless: GAME-14's run: Start twice, file 1 named "Li", the options, a copy, an erase, the file
rem opened into the opening. Then the title left alone, a picture of its ride and of two demos. The
rem save is in memory. Into out\run\.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot_sandbox || exit /b 1
if not exist out\run mkdir out\run
"%BIN%\oot_sandbox.exe" --title --script title ^
    --trace out\run\title.json --screenshot out\run\title.png --shots-at 60,130,212,270,400,528 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --title --script still --frames 2600 ^
    --screenshot out\run\title-alone.png --shots-at 200,600,1500,2100 %*
exit /b %errorlevel%
