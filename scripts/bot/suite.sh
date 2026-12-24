#!/usr/bin/env bash
# The harness checks (not the playthroughs, see real.sh), with each step's result. Every step runs and the exit
# code is the count of failures.
source "$(dirname "$0")/common.sh"; build
F=0
for s in check selftest; do
  echo "== $s"; "$(dirname "$0")/$s.sh" || { echo "FAILED: $s"; F=$((F+1)); }
done
exit $F
