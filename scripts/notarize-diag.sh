#!/usr/bin/env bash
# Usage: notarize-diag.sh <zip|dmg> <outdir>
# Signs NotaryDiag.app, submits it, polls Apple every 30 s with a timestamp, and staples on Accepted.
set -euo pipefail
MODE="$1"; OUT="$2"; APP="$OUT/NotaryDiag.app"
CAP_SECONDS=$((60 * 60))
ts() { date -u +%H:%M:%S; }
NOTARY=(--apple-id "$APPLE_ID" --team-id "$APPLE_TEAM_ID" --password "$APPLE_APP_PASSWORD")

codesign --force --options runtime --timestamp --sign "$APPLE_SIGNING_IDENTITY" "$APP"
codesign --verify --strict --verbose=2 "$APP"

if [[ "$MODE" == dmg ]]; then
  SUBMIT="$OUT/NotaryDiag.dmg"
  STAGE="$OUT/dmg-stage"; rm -rf "$STAGE"; mkdir -p "$STAGE"; cp -R "$APP" "$STAGE/"
  hdiutil create -srcfolder "$STAGE" -volname NotaryDiag -fs HFS+ -format UDZO -ov "$SUBMIT"
  codesign --force --timestamp --sign "$APPLE_SIGNING_IDENTITY" "$SUBMIT"
else
  SUBMIT="$OUT/NotaryDiag.zip"
  ditto -c -k --keepParent "$APP" "$SUBMIT"
fi

START=$SECONDS
echo "[$(ts)] submitting $SUBMIT"
xcrun notarytool submit "$SUBMIT" "${NOTARY[@]}" --output-format json > "$OUT/submit.json"
ID="$(jq -r .id "$OUT/submit.json")"
echo "[$(ts)] submission id $ID"

while :; do
  if ! xcrun notarytool info "$ID" "${NOTARY[@]}" --output-format json > "$OUT/info.json" 2> "$OUT/info.err"; then
    echo "[$(ts)] info query failed: $(cat "$OUT/info.err")"
  else
    STATUS="$(jq -r .status "$OUT/info.json")"
    echo "[$(ts)] status: $STATUS (elapsed $((SECONDS - START))s)"
    case "$STATUS" in
      Accepted) break ;;
      Invalid|Rejected) xcrun notarytool log "$ID" "${NOTARY[@]}" "$OUT/notary-log.json" || true; echo "rejected"; exit 65 ;;
    esac
  fi
  if (( SECONDS - START >= CAP_SECONDS )); then echo "[$(ts)] cap reached, still not decided"; exit 75; fi
  sleep 30
done
echo "[$(ts)] accepted after $((SECONDS - START))s"

if [[ "$MODE" == dmg ]]; then
  xcrun stapler staple "$SUBMIT" && xcrun stapler validate "$SUBMIT"
else
  xcrun stapler staple "$APP" && xcrun stapler validate "$APP"
fi
echo "[$(ts)] stapled and validated"
