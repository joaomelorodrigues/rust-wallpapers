#!/bin/bash
# Builds website/scenes.wasm, the scenes of the app for its page.
set -euo pipefail
cd "$(dirname "$0")/engine"
rustup target add wasm32-unknown-unknown
cargo build --release --locked --target wasm32-unknown-unknown --target-dir target
cp target/wasm32-unknown-unknown/release/engine.wasm ../scenes.wasm
echo "Built website/scenes.wasm ($(wc -c < ../scenes.wasm | tr -d ' ') bytes)"
