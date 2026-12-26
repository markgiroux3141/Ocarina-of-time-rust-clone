@echo off
rem GAME-13 milestones 3 to 6's tests: the seven runs (the lift, the bow's chest, the eye that
rem straightens the corridor, the well, the basement, Phantom Ganon's intro, the medallion), the
rem Poe sisters, Phantom Ganon, the way out, the set pieces (Bg_Mori_*, Obj_Blockstop,
rem Obj_Ice_Poly), the enemies (En_Test, En_Wallmas, En_Floormas, En_Bb), the bow, the schemas, and
rem the temple's draw config.
setlocal
call "%~dp0_env.bat"
cargo test --release -p oot_actors --test forest_runs --test forest_objects --test forest_medallion --test en_test --test en_wallmas --test en_floormas --test en_bb --test po_sisters --test boss_ganondrof --test bow --test schemas %*
if errorlevel 1 exit /b %errorlevel%
cargo test --release -p oot_import --test pack ported_draw_configs
exit /b %errorlevel%
