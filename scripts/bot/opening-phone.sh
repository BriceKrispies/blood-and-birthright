#!/usr/bin/env bash
# Opening on the phone backend against the web fixture (proves the harness, not the game).
# Usage: scripts/bot/opening-phone.sh [--graphics webgpu|webgl2] [--seed N]
source "$(dirname "$0")/common.sh"; build
timeout 240 "$BIN" run --scenario opening --backend phone --out "$OUT" --budget-s 120 "$@"
