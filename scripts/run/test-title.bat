@echo off
rem GAME-14's tests: the title screen (En_Mag), its demos, the file select (choosing, naming, the
rem options, copying, erasing, opening), "Hold" targeting, the save's side, the overlay's tables.
setlocal
call "%~dp0_env.bat"
cargo test --release -p oot_actors --test title --test targeting %*
if errorlevel 1 exit /b %errorlevel%
cargo test --release -p oot_game --lib file_select
if errorlevel 1 exit /b %errorlevel%
cargo test --release -p oot_game --lib sram
if errorlevel 1 exit /b %errorlevel%
cargo test --release -p oot_import --test pack the_file_selects_tables
exit /b %errorlevel%
