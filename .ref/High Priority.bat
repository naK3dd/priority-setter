@echo off
title CPU Priority Tweaker
mode con cols=60 lines=22
:: ==================== ADMIN CHECK ====================
net session >nul 2>&1
if %errorLevel% neq 0 (
    color 0C
    echo.
    echo   [ERROR] Administrator privileges required!
    echo.
    echo   Please right click this .bat file and select "Run as administrator".
    echo.
    pause
    exit
)

color 0B
cls

:menu
cls
echo   ========================================================
echo                      CPU Priority Tweaker                 
echo   ========================================================
echo                             NOTE:
echo   some games you may also have to set the launcher to
echo   priority for it to work. a good example would be
echo   cod. you have to set Call of Duty Launcher.exe and
echo   cod.exe both to priority. so if your game isn't
echo   showing priority in Task Manager or Process Lasso
echo   that's why. also some games anti-cheat prevent setting
echo   a High CPU Priority."
echo   ========================================================
echo.
echo   [1] Set CPU Priority for games
echo   [2] Remove CPU Priority Registry Keys
echo   [3] Exit
echo.

set /p option=Please select an option (1-3):

if "%option%"=="1" goto setPriority
if "%option%"=="2" goto removePriority
if "%option%"=="3" goto exitApp

echo Invalid choice! Please try again.
timeout /nobreak 2 >nul
goto menu

:setPriority
cls
set /p exeName=Type the game name (cod.exe): 
if "%exeName%"=="" goto setPriority

:choosePriority
cls
echo   ========================================================
echo                Select CPU Priority for %exeName%
echo   ========================================================
echo.
echo   [1] Normal
echo   [2] Above Normal
echo   [3] High
echo.
set /p priChoice=Please select a priority level (1-3): 

if "%priChoice%"=="1" (
    set "priValue=2"
    set "priName=Normal"
    goto applyPriority
)
if "%priChoice%"=="2" (
    set "priValue=6"
    set "priName=Above Normal"
    goto applyPriority
)
if "%priChoice%"=="3" (
    set "priValue=3"
    set "priName=High"
    goto applyPriority
)

echo Invalid choice! Please try again.
timeout /nobreak 2 >nul
goto choosePriority

:applyPriority
set basePath=HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\%exeName%
echo.
echo Creating keys for %exeName%...
reg add "%basePath%\PerfOptions" /f >nul
reg add "%basePath%\PerfOptions" /v CpuPriorityClass /t REG_DWORD /d %priValue% /f >nul
echo Success! %priName% CPU Priority applied to %exeName%.
echo.
pause
goto menu

:removePriority
cls
set /p exeName=Type the game name to remove (cod.exe): 
if "%exeName%"=="" goto removePriority
set basePath=HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\%exeName%
echo.
echo Deleting registry keys for %exeName%...
reg delete "%basePath%" /f >nul
echo Success! Settings for %exeName% have been removed.
echo.
pause
goto menu

:exitApp
exit
