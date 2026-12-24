#!/usr/bin/env bash
# usage: tools/blender/characters/run.sh <script.py> [args]; caps threads, memory and time.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
export OMP_NUM_THREADS=2
ulimit -v 12000000
script=$1; shift
exec timeout 600 /opt/bb-blender/bin/python "$here/$script" "$@"
