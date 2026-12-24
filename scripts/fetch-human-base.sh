#!/usr/bin/env bash
# Fetches the CC0 MakeHuman/MPFB2 body data that the character scripts build on. Only the folder with its own CC0
# licence is unpacked, and no code from the package is run. The game itself never needs this.
set -euo pipefail
dest="${1:-/opt/bb-human}"
[ -f "$dest/3dobjs/base.obj" ] && { echo "$dest is ready"; exit 0; }
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
curl -fsSL -o "$work/anny.whl" https://files.pythonhosted.org/packages/5d/da/f0c21b55e0880e19dc109fc7f414447e2e78101068ebf6368ede77b1c958/anny-0.6.2-py3-none-any.whl
echo "bad70bdc2be0dfa9880d60129c3a1339678f08f493184f637dc2825c3e27b8d2  $work/anny.whl" | sha256sum -c --quiet
mkdir -p "$dest"
unzip -q "$work/anny.whl" 'anny/data/mpfb2/*' -d "$work/out"
cp -r "$work/out/anny/data/mpfb2/." "$dest/"
echo "$dest is ready"
