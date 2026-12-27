@echo off
rem The kit's tests: Link compared with the port's update by update, projects made, drawn and followed as
rem their files change, the project format, the layers, and the original's names left in the kit.
setlocal
call "%~dp0_env.bat"
cargo test --release -p kit_compare -p kit_app -p kit_project -p kit_world -p kit_play -p kit_convert -p kit_script -p layering %*
exit /b %errorlevel%
