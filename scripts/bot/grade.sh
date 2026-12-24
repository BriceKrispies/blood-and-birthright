#!/usr/bin/env bash
# Offline grade of a run folder. Usage: scripts/bot/grade.sh <run-folder>
source "$(dirname "$0")/common.sh"
timeout 60 "$BIN" grade "$1"
