#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

WASM_PACK_VERSION=0.15.1
export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v rustup >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
fi
rustup target add wasm32-unknown-unknown

if ! command -v wasm-pack >/dev/null 2>&1; then
    mkdir -p "$HOME/.cargo/bin"
    release="wasm-pack-v${WASM_PACK_VERSION}-x86_64-unknown-linux-musl"
    curl -sSfL "https://github.com/rustwasm/wasm-pack/releases/download/v${WASM_PACK_VERSION}/${release}.tar.gz" |
        tar -xz --strip-components=1 -C "$HOME/.cargo/bin" "${release}/wasm-pack"
fi

bun install --frozen-lockfile
bun run build

rm -rf site
mkdir -p site/pkg
cp index.html index.js sw.js manifest.webmanifest favicon.png icon.svg icon-192.png icon-512.png og.png site/
cp -R dist fonts games site/
cp pkg/gb_emu.js pkg/gb_emu_bg.wasm site/pkg/
cp -R functions site/functions