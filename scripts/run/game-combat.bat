@echo off
rem Inside the Deku Tree on the ground floor of its first room, by one of its three Deku Babas (the
rem deku-tree-inside preset: the Kokiri Sword and the Deku Shield worn). Walk up to it and it
rem springs up: Q (Z) locks on (the battle camera), E (B) slashes, R raises the shield against its
rem bite. R alone (not locked on) is the guard: the stick tilts the shield. Cut while it's stretched
rem out it leaves a Deku Stick (Space picks it up), else Deku nuts. (Keese: game-cavern.bat; the
rem withered Deku Babas: game-enemies.bat withered.)
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
"%BIN%\oot.exe" --entrance ENTR_DEKU_TREE_0 --preset deku-tree-inside --at=60,0,-290,54739
exit /b %errorlevel%
