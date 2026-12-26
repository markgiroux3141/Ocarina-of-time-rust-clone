@echo off
rem GAME-15's tests: the seven runs (the Bolero, its warp, the temple's door, Darunia, the hammer on
rem the totem, Volvagia's intro, the medallion), the set pieces (Bg_Hidan_*, Obj_Warp2block, the
rem crater's Bg_Spot17_* and Efc_Erupc), the Gorons (En_Go2, En_Du, Demo_Du), Sheik (En_Xc), the
rem enemies (En_Fd, En_Bw, Door_Killer, En_Yukabyun), Volvagia, the hammer, slippery slopes, the schemas, and the
rem draw configs.
setlocal
call "%~dp0_env.bat"
cargo test --release -p oot_actors --test fire_runs --test hidan_objects --test crater_objects --test en_go2_adult --test en_du --test demo_du --test en_xc --test en_fd --test en_bw --test door_killer --test boss_fd --test hammer --test slopes --test schemas %*
if errorlevel 1 exit /b %errorlevel%
cargo test --release -p oot_import --test pack ported_draw_configs
exit /b %errorlevel%
