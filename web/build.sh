#!/usr/bin/env bash
# Builds the page into _site/. Needs: rustup target add wasm32-unknown-unknown
set -euo pipefail
cd "$(dirname "$0")/.."
cargo rustc --locked --release --lib --target wasm32-unknown-unknown --crate-type cdylib
mkdir -p _site
cp web/index.html web/style.css web/page.js web/rasura.mjs _site/
cp target/wasm32-unknown-unknown/release/rasura.wasm _site/
