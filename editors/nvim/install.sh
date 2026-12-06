#!/usr/bin/env bash
set -euo pipefail

INSTALL_DIR="$HOME/.local/share/tf2-vscript-ls"
REPO="https://github.com/ocet247/tf2-vscript-support"

for cmd in git cargo; do
    command -v "$cmd" >/dev/null || { echo "Missing: $cmd" >&2; exit 1; }
done

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

git clone --depth 1 "$REPO" "$TMP/src"
cd "$TMP/src"

RUSTFLAGS="-C target-cpu=native" cargo build --release

mkdir -p "$INSTALL_DIR"
cp target/release/tf2-vscript-ls "$INSTALL_DIR/"
rm -rf "$INSTALL_DIR/vscript_lib"
cp -r vscript_lib "$INSTALL_DIR/"

echo "Installed to $INSTALL_DIR"
echo "  server: $INSTALL_DIR/tf2-vscript-ls"
echo "  stdlib: $INSTALL_DIR/vscript_lib"