#!/usr/bin/env sh
# Build the Rust crate to WebAssembly into docs/pkg (served as-is by GitHub Pages).
set -e
cd "$(dirname "$0")"
wasm-pack build --release --target web --out-dir docs/pkg --no-typescript --no-pack
rm -f docs/pkg/.gitignore
ls -l docs/pkg
