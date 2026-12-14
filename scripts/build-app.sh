#!/usr/bin/env bash
# Builds the Rust sample into dist/NotaryDiag.app, with a nested helper like NoteCraft's bundle.
# Unsigned: the workflow signs the helper, then the app, with the entitlements in packaging/.
set -euo pipefail
OUT="${1:-dist}"
APP="$OUT/NotaryDiag.app"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Helpers"
cargo build --manifest-path "$ROOT/sample/Cargo.toml" --release --bins
cp "$ROOT/sample/target/release/notarydiag" "$APP/Contents/MacOS/notarydiag"
cp "$ROOT/sample/target/release/notarydiag-helper" "$APP/Contents/Helpers/notarydiag-helper"
cp "$ROOT/packaging/Info.plist" "$APP/Contents/Info.plist"
echo "built $APP"
