#!/bin/bash
# Builds dist/qallap@ahmadramaddann.github.io.zip, the GNOME extension.
set -euo pipefail
cd "$(dirname "$0")/.."
uuid=qallap@ahmadramaddann.github.io

linux/check-modules.sh
cargo build --locked --release -p qallap-wasm --target wasm32-unknown-unknown

stage=$(mktemp -d)
trap 'rm -r "$stage"' EXIT
cp linux/extension/* "$stage"
cp target/wasm32-unknown-unknown/release/qallap_wasm.wasm "$stage/qallap.wasm"
cp LICENSE "$stage"
mkdir -p dist
rm -f "dist/$uuid.zip"
(cd "$stage" && zip -qX - ./*) >"dist/$uuid.zip"
echo "dist/$uuid.zip"
