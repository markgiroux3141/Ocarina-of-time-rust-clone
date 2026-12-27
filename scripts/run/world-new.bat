@echo off
rem Makes a project in out\worlds from a level the builder exported (the folder with its level.json):
rem   world-new.bat my_world out\overworld\my_level
rem For a project that's there already, adds the level as another place, or gives the place its level
rem again after you've changed it:
rem   world-new.bat my_world out\overworld\my_level cave
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" kit || exit /b 1
if "%~2"=="" (
  echo world-new.bat NAME EXPORTED_LEVEL [PLACE]
  exit /b 1
)
set "place=%~3"
if not defined place set "place=start"
if exist "out\worlds\%~1\project.json" (
  "%BIN%\kit.exe" place "out\worlds\%~1" %place% --level "%~2"
) else (
  "%BIN%\kit.exe" new "out\worlds\%~1" --level "%~2" --place %place%
)
exit /b %errorlevel%
