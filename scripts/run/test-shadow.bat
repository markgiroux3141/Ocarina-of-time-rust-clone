@echo off
rem GAME-17's tests: the four runs (the Nocturne, its warp, Bongo Bongo's intro, the medallion), the Lens
rem of Truth, the set pieces (Bg_Haka_*), Dead Hand, Bongo Bongo, Sheik, Impa, the Nocturne's shadow and
rem cuccos, the schemas, and the draw configs.
setlocal
call "%~dp0_env.bat"
cargo test --release -p oot_actors --test shadow_runs --test lens --test haka_objects --test en_dh --test boss_sst --test en_xc --test demo_im --test demo_shd --test en_syateki_niw --test bg_haka_sgami --test en_floormas --test schemas %*
if errorlevel 1 exit /b %errorlevel%
cargo test --release -p oot_import --test pack ported_draw_configs
exit /b %errorlevel%
