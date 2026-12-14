#!/usr/bin/env bash
# Builds a tiny Hello.app bundle (C program) for notarization tests. Output: dist/NotaryDiag.app
set -euo pipefail
OUT="${1:-dist}"
APP="$OUT/NotaryDiag.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS"
cat > "$OUT/main.c" <<'C'
#include <stdio.h>
int main(void) { puts("NotaryDiag"); return 0; }
C
clang -O2 -o "$APP/Contents/MacOS/NotaryDiag" "$OUT/main.c"
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>NotaryDiag</string>
  <key>CFBundleIdentifier</key><string>org.example.notarydiag</string>
  <key>CFBundleName</key><string>NotaryDiag</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.0.1</string>
  <key>CFBundleVersion</key><string>1</string>
</dict></plist>
PLIST
echo "built $APP"
