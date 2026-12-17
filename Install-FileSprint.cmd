@echo off
rem Builds (from the source folder) or copies (from the office zip) FileSprint and installs it for this user.
set "HERE=%~dp0"
if exist "%HERE%install.ps1" (set "PS1=%HERE%install.ps1") else (set "PS1=%HERE%scripts\install.ps1")
powershell -NoProfile -ExecutionPolicy Bypass -File "%PS1%" -Desktop
if errorlevel 1 echo. & echo The install did not finish. Read the message above.
pause
