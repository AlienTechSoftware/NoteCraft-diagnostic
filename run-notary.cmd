@echo off
rem Builds the Rust sample (sample\) and runs it on this machine. The signed .app for Apple is built by
rem scripts\build-app.sh in the notary workflow, not here.
setlocal
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
  echo ERROR: cargo not found on PATH. Install Rust ^(https://rustup.rs^) and reopen this window.
  exit /b 1
)

echo === Build ===
cargo build --manifest-path sample\Cargo.toml --release --bins
if errorlevel 1 (
  echo ERROR: build failed.
  exit /b 1
)

echo === Run ===
sample\target\release\notarydiag.exe
exit /b %errorlevel%
