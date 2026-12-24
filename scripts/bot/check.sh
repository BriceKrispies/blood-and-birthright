#!/usr/bin/env bash
# Formatting, lint and the routine suite. Usage: scripts/bot/check.sh
source "$(dirname "$0")/common.sh"
timeout 300 cargo fmt -p bb-bot --manifest-path "$ROOT/Cargo.toml" -- --check
timeout 300 cargo clippy -j2 -p bb-bot --all-targets --manifest-path "$ROOT/Cargo.toml" -- -D warnings
timeout 300 cargo test -j2 -p bb-bot --manifest-path "$ROOT/Cargo.toml"
