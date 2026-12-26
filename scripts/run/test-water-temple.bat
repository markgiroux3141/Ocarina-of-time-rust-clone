@echo off
rem GAME-16's tests: the six runs (the Serenade, its warp, Ruto, the water lowered, Morpha's intro, the
rem medallion), the set pieces (Bg_Ice_*, Bg_Mizu_*, En_Stream, En_Blkobj), King Zora, Sheik, the
rem enemies (Freezard, Shell Blade, Spike, flying pots, the scythe), Dark Link, Morpha, the schemas,
rem and the draw configs.
setlocal
call "%~dp0_env.bat"
cargo test --release -p oot_actors --test water_runs --test ice_objects --test mizu_objects --test en_kz --test en_xc --test en_fz --test en_sb --test en_ny --test en_tubo_trap --test bg_haka_sgami --test en_torch2 --test boss_mo --test schemas %*
if errorlevel 1 exit /b %errorlevel%
cargo test --release -p oot_import --test pack ported_draw_configs
exit /b %errorlevel%
