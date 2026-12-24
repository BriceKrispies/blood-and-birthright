# Shared settings for the bot scripts. Sourced, not run.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/target-bot}"
BIN="$CARGO_TARGET_DIR/debug/bb-bot"
APP="$CARGO_TARGET_DIR/debug/bb-fixture-native"
OUT="${BB_BOT_OUT:-$ROOT/crates/bot/bot-runs}"
mkdir -p "$OUT"
build() {
  timeout 300 cargo build -j2 -p bb-bot --manifest-path "$ROOT/Cargo.toml"
}
