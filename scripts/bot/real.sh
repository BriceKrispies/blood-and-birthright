#!/usr/bin/env bash
# One run against the real game. Builds the bot and the game, stages the game outside the repository and plays it.
# Usage: scripts/bot/real.sh desktop|phone <scenario> [--watch] [bb-bot run options]
# The full playthrough, New Game to the chronicle and back to the title: scripts/bot/real.sh desktop bargain
# --watch (desktop) plays in a window on your own screen ($DISPLAY) in place of a hidden one. The bot then holds
# your mouse and keyboard. To stop it, click on any other window (it stops at once when the game loses the focus),
# or press Ctrl-C in the terminal.
# One game at a time: each run renders in software and takes every core it can get.
source "$(dirname "$0")/common.sh"
kind="${1:?desktop or phone}"; scenario="${2:?scenario}"; shift 2
STAGE="${BB_BOT_STAGE:-/tmp/bb-bot-stage}"
mkdir -p "$STAGE"
watch=""
args=()
for a in "$@"; do
  if [ "$a" = "--watch" ]; then watch=1; else args+=("$a"); fi
done
set -- "${args[@]+"${args[@]}"}"
if [ -n "$watch" ]; then
  [ "$kind" = desktop ] || { echo "--watch is for the desktop game" >&2; exit 2; }
  : "${DISPLAY:?--watch needs DISPLAY}"
  echo "The bot is about to take your mouse and keyboard on $DISPLAY. Click another window, or Ctrl-C here, to stop."
  sleep 5
  set -- --display "$DISPLAY" "$@"
fi
build
case "$kind" in
  desktop)
    CARGO_TARGET_DIR="$CARGO_TARGET_DIR-game" timeout 900 cargo build -j2 -p bb-game --bin blood-and-birthright \
      --manifest-path "$ROOT/Cargo.toml"
    cp "$CARGO_TARGET_DIR-game/debug/blood-and-birthright" "$STAGE/"
    rm -rf "$STAGE/assets"; cp -r "$ROOT/assets" "$STAGE/assets"
    timeout 11000 "$BIN" run --scenario "$scenario" --backend desktop --app "$STAGE/blood-and-birthright" \
      --window 960x540 --out "$OUT" --budget-s 10800 "$@"
    ;;
  phone)
    (cd "$ROOT" && CARGO_TARGET_DIR="$CARGO_TARGET_DIR-web" timeout 900 scripts/build-web.sh dev)
    for d in characters environment; do
      [ -d "$ROOT/dist/web/assets/$d" ] || cp -r "$ROOT/assets/$d" "$ROOT/dist/web/assets/"
    done
    port="${BB_BOT_PORT:-8791}"
    timeout 11100 python3 -m http.server "$port" --bind 127.0.0.1 --directory "$ROOT/dist/web" >/dev/null 2>&1 &
    server=$!
    trap 'kill "$server" 2>/dev/null || true' EXIT
    timeout 11000 "$BIN" run --scenario "$scenario" --backend phone --graphics webgl2 \
      --url "http://127.0.0.1:$port/index.html" --out "$OUT" --budget-s 10800 "$@"
    ;;
  *) echo "first argument must be desktop or phone" >&2; exit 2 ;;
esac
