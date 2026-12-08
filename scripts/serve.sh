#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
bun run build
bun run serve
