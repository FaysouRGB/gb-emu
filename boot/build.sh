#!/bin/bash
set -eu
cd "$(dirname "$0")"
rgbasm -o boot.o boot.asm
rgblink -o boot.gb boot.o
head -c 256 boot.gb > boot.bin