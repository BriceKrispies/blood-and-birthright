#!/usr/bin/env bash
# One run against the real game. Builds the bot and the game, stages the game outside the repository and plays it.
# Usage: scripts/bot/real.sh desktop|phone <scenario> [bb-bot run options]
# One game at a time: each run renders in software and takes every core it can get.
source "$(dirname "$0")/common.sh"
kind="${1:?desktop or phone}"; scenario="${2:?scenario}"; shift 2
STAGE="${BB_BOT_STAGE:-/tmp/bb-bot-stage}"
mkdir -p "$STAGE"
build
case "$kind" in
  desktop)
    CARGO_TARGET_DIR="$CARGO_TARGET_DIR-game" timeout 900 cargo build -j2 -p bb-game --bin blood-and-birthright \
      --manifest-path "$ROOT/Cargo.toml"
    cp "$CARGO_TARGET_DIR-game/debug/blood-and-birthright" "$STAGE/"
    rm -rf "$STAGE/assets"; cp -r "$ROOT/assets" "$STAGE/assets"
    timeout 6000 "$BIN" run --scenario "$scenario" --backend desktop --app "$STAGE/blood-and-birthright" \
      --out "$OUT" --budget-s 5800 "$@"
    ;;
  phone)
    (cd "$ROOT" && CARGO_TARGET_DIR="$CARGO_TARGET_DIR-web" timeout 900 scripts/build-web.sh dev)
    for d in characters environment; do
      [ -d "$ROOT/dist/web/assets/$d" ] || cp -r "$ROOT/assets/$d" "$ROOT/dist/web/assets/"
    done
    port="${BB_BOT_PORT:-8791}"
    timeout 6100 python3 -m http.server "$port" --bind 127.0.0.1 --directory "$ROOT/dist/web" >/dev/null 2>&1 &
    server=$!
    trap 'kill "$server" 2>/dev/null || true' EXIT
    timeout 6000 "$BIN" run --scenario "$scenario" --backend phone --graphics webgl2 \
      --url "http://127.0.0.1:$port/index.html" --out "$OUT" --budget-s 5800 "$@"
    ;;
  *) echo "first argument must be desktop or phone" >&2; exit 2 ;;
esac
