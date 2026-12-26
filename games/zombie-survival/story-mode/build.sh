#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --target-dir ../target --locked --target wasm32-unknown-unknown -p second-bell
wasm-bindgen ../target/wasm32-unknown-unknown/debug/second_bell.wasm --target web --out-dir pkg
