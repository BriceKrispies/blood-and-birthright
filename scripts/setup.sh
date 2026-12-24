#!/usr/bin/env bash
# Prepares a fresh Ubuntu 24.04 machine to build, render and test the game. Safe to run again.
set -euo pipefail
SUDO=""; [ "$(id -u)" = 0 ] || SUDO=sudo
BLENDER_ENV="${BB_BLENDER_ENV:-/opt/bb-blender}"
WASM_BINDGEN=0.2.130
$SUDO apt-get update -qq
$SUDO env DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
  mesa-vulkan-drivers vulkan-tools libvulkan1 xvfb xdotool xinput openbox ffmpeg tesseract-ocr mingw-w64 \
  libxkbcommon-x11-0 libasound2-dev pkg-config libgl1 libegl1 libsm6 libxi6 libxfixes3 libxrender1
rustup target add wasm32-unknown-unknown x86_64-pc-windows-gnu
rustup component add clippy rustfmt
wasm-bindgen --version 2>/dev/null | grep -q "$WASM_BINDGEN" || cargo install wasm-bindgen-cli --version "$WASM_BINDGEN" --locked
# Blender runs as its official Python module, so no desktop install is needed.
[ -x "$BLENDER_ENV/bin/python" ] || uv venv --python 3.13 "$BLENDER_ENV"
uv pip install -q --python "$BLENDER_ENV/bin/python" bpy==5.3.1 numpy pillow
"$BLENDER_ENV/bin/python" -c 'import bpy; print("Blender", bpy.app.version_string)'
"$(dirname "$0")/fetch-human-base.sh"
