@echo off
rem Builds the NoteCraft launcher (dialog-test\) and opens its window. The launcher starts the
rem real NoteCraft app. The notary sample is run-notary.cmd.
setlocal
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
  echo ERROR: cargo not found on PATH. Install Rust ^(https://rustup.rs^) and reopen this window.
  exit /b 1
)

echo === Build ===
cargo build --manifest-path dialog-test\Cargo.toml --release
if errorlevel 1 (
  echo ERROR: build failed.
  exit /b 1
)

echo === Open ===
rem "start" opens the window and returns at once, so this console can close.
start "" "dialog-test\target\release\nc-dialog-themes.exe"
exit /b 0
