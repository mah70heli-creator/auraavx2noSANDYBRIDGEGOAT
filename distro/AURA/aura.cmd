@echo off
rem AURA launcher menu. Pass command-line switches to bypass the menu.
rem aura.cmd -PipelineOptions : choose Full, Balanced, Fast or toggle Lazy Pipeline Compilation
rem aura.cmd -PrepareShaders  : prepare shaders using the selected shader_preparation mode

if not "%~1"=="" goto direct

:menu
cls
echo ==========================================
echo             AURA LAUNCHER
echo ==========================================
echo.
echo  1. Launch game
echo  2. Pipeline options
echo  3. Prepare shaders now
echo  4. Exit
echo.
set /p "choice=Select 1-4: "

if "%choice%"=="1" goto play
if "%choice%"=="2" goto options
if "%choice%"=="3" goto prepare
if "%choice%"=="4" exit /b 0
echo Invalid choice. Please enter 1, 2, 3 or 4.
pause
goto menu

:options
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch-aura.ps1" -PipelineOptions
if errorlevel 1 pause
goto menu

:prepare
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch-aura.ps1" -PrepareShaders
if errorlevel 1 pause
goto menu

:play
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch-aura.ps1" -SeriesS
pause
exit /b

:direct
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch-aura.ps1" -SeriesS %*
pause
