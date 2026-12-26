@echo off
rem GAME-18's tests: the six runs, the Spirit Temple's set pieces (Bg_Jya_*, Mir_Ray), the fortress's and the
rem desert's objects and Gerudos, the horseback archery, the Iron Knuckle, Twinrova, Nabooru, the bg actors'
rem places in the collision, the drained Lake Hylia, ice traps, the Leevers, the schemas, the sandstorm and the draw configs.
setlocal
call "%~dp0_env.bat"
cargo test --release -p oot_actors --test spirit_runs --test jya_objects --test gerudo_objects --test gerudos --test en_geldb --test en_daiku --test en_ik --test boss_tw --test archery --test bow --test demo_6k --test dyna_sources --test bg_spot06_objects --test ice_trap --test climb --test en_reeba --test en_xc --test schemas %*
if errorlevel 1 exit /b %errorlevel%
cargo test --release -p oot_game --lib sandstorm
if errorlevel 1 exit /b %errorlevel%
cargo test --release -p oot_import --test pack ported_draw_configs
exit /b %errorlevel%
