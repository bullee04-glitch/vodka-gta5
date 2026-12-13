@echo off
setlocal
rem GTA VI - VODKA 0.7.0 MAIN BUILD: raw mouse input + GTA V controls profile.
rem Vodka does not read CNF controls.ini format; it reads bindings.ini.
rem This folder's bindings.ini (translated from controls.ini) is the source of
rem truth; it is mirrored to %LOCALAPPDATA%\VODKA\bindings.ini for the GUI launcher.
rem Paths default to the standard install layout; override with LARP_EXE,
rem LARP_GAME_DIR, LARP_GAME_EXE, LARP_DATA_DIR or LARP_CACHE_DIR.

set "BASE=%~dp0"
set "VODKA_DIR=%LOCALAPPDATA%\VODKA"
if not defined LARP_EXE set "LARP_EXE=%VODKA_DIR%\vodka.exe"
if not defined LARP_GAME_DIR set "LARP_GAME_DIR=%USERPROFILE%\victory-data\game"
if not defined LARP_GAME_EXE set "LARP_GAME_EXE=%LARP_GAME_DIR%\game_scarlett_master.exe"
if not defined LARP_DATA_DIR set "LARP_DATA_DIR=%APPDATA%\app.skuza.vodka\data-main"
if not defined LARP_CACHE_DIR set "LARP_CACHE_DIR=%APPDATA%\app.skuza.vodka\cache"

rem --- GTA V bindings: profile file wins (env), mirrored to the install dir for the GUI launcher ---
if exist "%BASE%bindings.ini" copy /y "%BASE%bindings.ini" "%VODKA_DIR%\bindings.ini" >nul
if exist "%BASE%controls.ini" copy /y "%BASE%controls.ini" "%LARP_DATA_DIR%\7952987A\controls.ini" >nul

rem --- Raw mouse input: MnK on, 1:1 NativeAim look hook (NativeAim=1 in bindings.ini),
rem     dedicated WM_INPUT raw-input thread pinned on (default on; =0 would fall back to window pump) ---
set "LARP_MNK=1"
set "LARP_MNK_BINDINGS=%BASE%bindings.ini"
set "LARP_MOUSE_RAW_THREAD=1"

rem --- Force NVIDIA shader heap: Vodka nvprofile sets it (2048 MiB profile). Exit 0 = already set.
rem     Exit 2 = needs administrator once: elevate automatically (one UAC prompt), then re-check. ---
"%LARP_EXE%" nvprofile >> "%BASE%run-vodka.log" 2>&1
if %ERRORLEVEL% equ 2 (
    echo Shader heap not set yet - forcing it now via administrator prompt...
    powershell -NoProfile -Command "Start-Process -FilePath $env:LARP_EXE -ArgumentList 'nvprofile' -Verb RunAs -Wait"
    "%LARP_EXE%" nvprofile >> "%BASE%run-vodka.log" 2>&1
)
if %ERRORLEVEL% equ 1 echo WARNING: shader heap could not be forced - the game may exit 0x887A0005 after loading. Fix once as administrator: "%LARP_EXE%" nvprofile

rem --- Display / runtimes (same folders the Vodka launcher uses) ---
set "LARP_RESOLUTION=2560x1440"
set "LARP_DLSS_PATH=%VODKA_DIR%\dlss"
set "LARP_STREAMLINE_DIR=%VODKA_DIR%\streamline"
set "LARP_FSR_PATH=%VODKA_DIR%\fsr"
set "LARP_SHADER_REPLACE=%VODKA_DIR%\shader-replace"
rem MFG launcher: use the bundled MFGUnlocker.dll (v1.7.3, MIT) in this profile when present, else the install-dir copy.
if exist "%BASE%mfg\MFGUnlocker.dll" (set "LARP_MFG_UNLOCKER=%BASE%mfg\MFGUnlocker.dll") else (set "LARP_MFG_UNLOCKER=%VODKA_DIR%\mfg\MFGUnlocker.dll")

"%LARP_EXE%" run "%LARP_GAME_EXE%" --execute --console series-s >> "%BASE%run-vodka.log" 2>&1

rem F10 edits land in LARP_MNK_BINDINGS (profile file); mirror it back to the install dir so the GUI launcher sees the same bindings.
if exist "%BASE%bindings.ini" copy /y "%BASE%bindings.ini" "%VODKA_DIR%\bindings.ini" >nul
endlocal
