#!/usr/bin/env bash
# The whole bot suite, with each step's result. Stops nothing early: every step runs and the exit code is the count of failures.
source "$(dirname "$0")/common.sh"; build
F=0
for s in check opening-phone opening-desktop negative selftest; do
  echo "== $s"; "$(dirname "$0")/$s.sh" || { echo "FAILED: $s"; F=$((F+1)); }
done
exit $F
