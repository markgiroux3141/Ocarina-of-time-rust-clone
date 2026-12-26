@rem Shared settings for the scripts in this folder. Each script calls this after its
@rem setlocal, so nothing leaks into your terminal. Don't run it on its own.
@rem
@rem Keep TARGET_NAME: every session reuses this build folder (docs/ARCHITECTURE-PLAN.md,
@rem section 4). A session that imports a new pack format into a new data folder changes DATA_NAME.
set "TARGET_NAME=game26"
set "DATA_NAME=data38"

@rem The repo's root: two folders up from this file.
for %%I in ("%~dp0..\..") do set "REPO=%%~fI"
set "CARGO_TARGET_DIR=%REPO%\target\%TARGET_NAME%"
@rem The game and the tests find the pack here (oot_game::pack::ENV_DATA_DIR).
set "OOT_DATA_DIR=%REPO%\out\%DATA_NAME%"
@rem The game's save file (the cartridge's SRAM) goes here (oot_game::pack::ENV_SAVE_DIR):
@rem user data, kept out of the repo by the ignored out folder.
set "OOT_SAVE_DIR=%REPO%\out\saves"
set "BIN=%CARGO_TARGET_DIR%\release"
cd /d "%REPO%"
exit /b 0
