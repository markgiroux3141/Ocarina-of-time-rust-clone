@echo off
rem GAME-19's tests: the spells and the magic arrows, Ganon's Castle (its trials, barriers, pillars and bridge),
rem Ganondorf, the escape, Ganon, the last cutscenes, the credits and the ending's runs, Granny, the schemas.
setlocal
call "%~dp0_env.bat"
cargo test --release -p oot_actors --test spells --test arrows --test ganons_castle --test boss_ganon --test en_ganon_mant --test escape --test en_horse_zelda --test demo_6k --test demo_du --test demo_gt --test boss_ganon2 --test last_cutscenes --test en_xc --test credits --test ending_runs --test en_ds --test fragments --test schemas %*
exit /b %errorlevel%
