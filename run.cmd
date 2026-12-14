@echo off
rem Builds the sample app (scripts/build-app.sh) and runs it.
rem Needs Git for Windows (bash) and LLVM clang on PATH.
setlocal
cd /d "%~dp0"

rem Prefer Git Bash: C:\Windows\System32\bash.exe is WSL and would run the script in the wrong place.
set "BASH=%ProgramFiles%\Git\bin\bash.exe"
if not exist "%BASH%" set "BASH=%ProgramFiles%\Git\usr\bin\bash.exe"
if not exist "%BASH%" set "BASH=bash"

where clang >nul 2>nul
if errorlevel 1 (
  echo ERROR: clang not found on PATH. Install LLVM ^(https://releases.llvm.org^) and reopen this window.
  exit /b 1
)

if not exist dist mkdir dist

echo === Build ===
"%BASH%" scripts/build-app.sh dist
if errorlevel 1 (
  echo ERROR: build failed.
  exit /b 1
)

echo === Run ===
rem The binary has no .exe extension, so cmd cannot start it directly; Git Bash runs it.
"%BASH%" -c "./dist/NotaryDiag.app/Contents/MacOS/NotaryDiag"
exit /b %errorlevel%
