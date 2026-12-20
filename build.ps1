# Build the Rust crate to WebAssembly into docs/pkg (served as-is by GitHub Pages).
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
wasm-pack build --release --target web --out-dir docs/pkg --no-typescript --no-pack
Remove-Item -Force -ErrorAction SilentlyContinue docs/pkg/.gitignore
Get-ChildItem docs/pkg
