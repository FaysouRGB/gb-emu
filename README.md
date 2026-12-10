# Faycal's Game Boy Emulator

[![CI](https://github.com/FaysouRGB/gb-emu/actions/workflows/ci.yml/badge.svg?style=flat-square)](https://github.com/FaysouRGB/gb-emu/actions/workflows/ci.yml)
[![Play in browser](https://img.shields.io/badge/play-in%20browser-brightgreen?style=flat-square)](https://gb.faycal-beghalia.dev)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
![Rust → WebAssembly](https://img.shields.io/badge/Rust-WebAssembly-dea584?logo=rust&style=flat-square)

![Game Boy emulator running Tobu Tobu Girl, Pokémon Green, Aoki Densetsu Shoot! and Bitterroot](img/banner.png)

Written in Rust and compiled to WebAssembly. Runs in the browser with sound, saves and its own boot ROM.

**[Play it in your browser!](https://gb.faycal-beghalia.dev)**

## Features

| Part       | What's done                                                                                  |
| ---------- | -------------------------------------------------------------------------------------------- |
| CPU        | Every SM83 instruction                                                                       |
| Graphics   | Background, window, sprites, OAM DMA                                                         |
| Sound      | Square channels, wave and noise channels, stereo mixing                                      |
| Cartridges | Main formats supported, saves kept in the browser                                            |
| Boot       | A custom boot ROM with its own logo animation and chime                                      |
| Web        | Mobile support, keyboard and gamepad controls, installable as an app that also works offline |

## Building

You need [Rust](https://rustup.rs), [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/) and [Bun](https://bun.sh). Run:

```sh
scripts/serve.sh
```

Then open <http://localhost:8000>.

To run the tests:

```sh
cargo test --release
```

## What was the hardest part about the project

The hardest part for me was understanding how the APU (the sound chip) works. I also had trouble emulating the hardware bugs of the real Game Boy because it made me add special cases that "sabotage" the normal flow of the code. Some games rely on them, so leaving them out breaks those games. But with a good guide on the side it was more about being long than hard (all the CPU instructions become variants at some point).

## License

MIT, see [LICENSE](LICENSE). The Silkscreen font is under the SIL Open Font License, see [fonts/OFL.txt](fonts/OFL.txt).

## Credits

- [Blargg](https://github.com/retrio/gb-test-roms): test ROMs used in the test suite
- [Tobu Tobu Girl](https://github.com/SimonLarsen/tobutobugirl) by Tangram Games: the bundled game, code under MIT (see [games/tobu-tobu-girl/LICENSE](games/tobu-tobu-girl/LICENSE)), art and music under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
- [Silkscreen](https://github.com/googlefonts/silkscreen) by Jason Kottke: the pixel font
- [Bootix](https://github.com/Hacktix/Bootix): inspiration for the boot animation
