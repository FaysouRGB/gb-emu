#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
wasm-pack build --target web
python3 -m http.server 8000