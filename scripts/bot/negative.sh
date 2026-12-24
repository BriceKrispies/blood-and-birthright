#!/usr/bin/env bash
# Honest failure: the card never appears (phone fixture with ?nocard, desktop fixture with --nocard).
# Both must exit nonzero and keep their evidence. Usage: scripts/bot/negative.sh
source "$(dirname "$0")/common.sh"; build
URL="file://$ROOT/crates/bot/fixtures/web/index.html?nocard=1"
set +e
timeout 240 "$BIN" run --scenario opening --backend phone --url "$URL" --out "$OUT" --budget-s 60; P=$?
timeout 240 "$BIN" run --scenario opening --backend desktop --app "$APP" --app-arg --nocard --window-title Blood --out "$OUT" --budget-s 60; D=$?
set -e
echo "negative phone exit $P, negative desktop exit $D (both must be nonzero)"
[ "$P" -ne 0 ] && [ "$D" -ne 0 ]
