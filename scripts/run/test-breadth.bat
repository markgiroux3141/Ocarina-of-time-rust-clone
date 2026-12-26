@echo off
rem GAME-20's tests: the bowling alley and the Bombchus, the shooting galleries, the treasure box shop, the masks,
rem the shops, the side quests, the beans, the pond, the last actors, the rumble, Navi, the gaps closed, the schemas.
setlocal
call "%~dp0_env.bat"
cargo test --release -p oot_actors --test bowling --test en_bom_chu --test shooting_gallery --test treasure_box_shop --test masks --test side_quests --test obj_bean --test fishing --test en_clear_tag --test en_go --test unused_actors --test rumble --test navi --test leftovers --test schemas %*
exit /b %errorlevel%
