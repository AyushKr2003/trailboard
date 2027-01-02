@echo off
rem Runs Trailboard and puts its logs in "trailboard-logs" on the Desktop.
setlocal
for /f "usebackq delims=" %%D in (`powershell -NoProfile -Command "[Environment]::GetFolderPath('Desktop')"`) do set "LOGS=%%D\trailboard-logs"
if not exist "%LOGS%" mkdir "%LOGS%"
cd /d "%~dp0"
ver > "%LOGS%\system.txt"
powershell -NoProfile -Command "Get-CimInstance Win32_VideoController | Format-List Name, DriverVersion" >> "%LOGS%\system.txt"
echo Trailboard is running. Leave this window open; it closes the log when you quit.
set RUST_BACKTRACE=1
rem A line a second on what drawing costs.
set TRAILBOARD_PERF=1
trailboard.exe %* 2> "%LOGS%\trailboard-log.txt"
echo exit code %ERRORLEVEL% >> "%LOGS%\trailboard-log.txt"
if exist "%LOCALAPPDATA%\Trailboard\crash.log" copy /y "%LOCALAPPDATA%\Trailboard\crash.log" "%LOGS%" > nul
echo.
echo The logs are in %LOGS%
pause
