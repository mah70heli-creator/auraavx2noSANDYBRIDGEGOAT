@echo off
rem AURA - GTX 16 / DXR 1.0 (Xbox Series S)
rem aura.cmd -PipelineOptions : choose Full, Balanced, Fast or toggle Lazy Pipeline Compilation
rem aura.cmd -PrepareShaders  : prepare shaders using the selected shader_preparation mode
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch-aura.ps1" -SeriesS %*
pause
