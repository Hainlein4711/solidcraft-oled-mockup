#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/oled_mockup.wasm -o oled-mockup/oled-mockup.wasm
"$CLI" plugin check oled-mockup
rm -f oled-mockup.zip
(cd oled-mockup && zip -rq ../oled-mockup.zip plugin.json oled-mockup.wasm oled-matrix.wgsl)
echo "done: oled-mockup.zip"
