# Game Boy Emulator

[![CI](https://github.com/FaysouRGB/gb-emu/actions/workflows/ci.yml/badge.svg?style=flat-square)](https://github.com/FaysouRGB/gb-emu/actions/workflows/ci.yml)
[![Play in browser](https://img.shields.io/badge/play-in%20browser-brightgreen?style=flat-square)](https://gb.faycal-beghalia.dev)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
![Rust → WebAssembly](https://img.shields.io/badge/Rust-WebAssembly-dea584?logo=rust&style=flat-square)

![Game Boy emulator running Tobu Tobu Girl, Pokémon Green, Aoki Densetsu Shoot! and Bitterroot](img/demo.gif)

A Game Boy (DMG) emulator written from scratch in Rust and compiled to WebAssembly. It runs in the browser on desktop and phones, with sound, battery saves and its own boot ROM.

**[Play it in your browser](https://gb.faycal-beghalia.dev)**

## Features

| Part       | What is emulated                                                                                                                      |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| CPU        | Every SM83 instruction, with memory accesses timed to the cycle, the HALT bug and the OAM corruption bug                              |
| Graphics   | Background, window and sprites, OAM DMA                                                                                               |
| Sound      | Both square channels (with sweep), the wave and noise channels, stereo mixing and a high-pass filter                                  |
| Cartridges | No MBC, MBC1, MBC2, MBC3 and MBC5, with battery saves kept in the browser                                                             |
| Boot       | A custom boot ROM with its own logo animation and chime, see [boot/](boot/README.md)                                                  |
| Web        | On-screen buttons with multi-touch, keyboard and gamepad controls, fullscreen and mute, installable as an app that also works offline |

## Controls

| Game Boy | Keyboard    | Gamepad             |
| -------- | ----------- | ------------------- |
| D-pad    | Arrow keys  | D-pad or left stick |
| A        | `X`         | Right face button   |
| B        | `Z`         | Bottom face button  |
| Start    | `Enter`     | Start / Menu        |
| Select   | `Backspace` | Select / View       |

On phones and tablets, use the on-screen buttons. Gamepads can also be used.

## Accuracy

The emulator passes these test ROMs by Blargg, run automatically with `cargo test`:

| Test           | What it checks                                              | Result |
| -------------- | ----------------------------------------------------------- | ------ |
| `cpu_instrs`   | Every CPU instruction                                       | Passed |
| `instr_timing` | How many cycles each instruction takes                      | Passed |
| `mem_timing_1` | When reads and writes happen inside an instruction          | Passed |
| `mem_timing_2` | Same for read-modify-write instructions                     | Passed |
| `oam_bug`      | Sprite memory corruption caused by the CPU                  | Passed |
| `dmg_sound`    | Sound registers, length counters, sweep and wave RAM quirks | Passed |

## Project layout

| Path                                   | Contents                             |
| -------------------------------------- | ------------------------------------ |
| `src/cpu/`                             | Instruction decoding and execution   |
| `src/ppu.rs`                           | Graphics                             |
| `src/apu/`                             | Sound, one file per channel          |
| `src/cartridge.rs`                     | ROM, RAM and memory bank controllers |
| `src/bus.rs`                           | Memory map connecting all the parts  |
| `src/timer.rs`, `src/joypad.rs`        | Timer and buttons                    |
| `src/lib.rs`                           | The API exposed to JavaScript        |
| `boot/`                                | The boot ROM, in SM83 assembly       |
| `tests/`                               | The test ROMs and their runner       |
| `index.html`, `index.js`, `styles.css` | The web page                         |
| `sw.js`                                | Caches the site for offline play     |
| `games/`                               | Bundled games, each with its licence |
| `scripts/`                             | Local server, deploy build, og image |

## Building

You need [Rust](https://rustup.rs), [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/) and [Bun](https://bun.sh).

```sh
bun install
bun run build
bun run serve
```

Then open <http://localhost:8000>. `scripts/serve.sh` does all three steps.

To build the site for deployment into `site/`, run `bun run pages`. It installs Rust and wasm-pack first when they are missing, which is what Cloudflare Pages uses with:

| Setting                | Value                   |
| ---------------------- | ----------------------- |
| Build command          | `bash scripts/pages.sh` |
| Build output directory | `site`                  |

The link preview image `og.png` is a screenshot of `scripts/og.html`, taken with headless Chrome while `bun run serve` is running:

```sh
chrome --headless --window-size=1200,630 --virtual-time-budget=90000 --screenshot=og.png "http://localhost:8000/scripts/og.html?url=gb.faycal-beghalia.dev&frames=1000"
```

To run the tests:

```sh
cargo test --release
```

## License

MIT, see [LICENSE](LICENSE). The Silkscreen font is under the SIL Open Font License, see [fonts/OFL.txt](fonts/OFL.txt).

## Credits

- [Blargg](https://github.com/retrio/gb-test-roms): test ROMs used in the test suite
- [Tobu Tobu Girl](https://github.com/SimonLarsen/tobutobugirl) by Tangram Games: the bundled game, code under MIT (see [games/tobu-tobu-girl/LICENSE](games/tobu-tobu-girl/LICENSE)), art and music under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
- [Silkscreen](https://github.com/googlefonts/silkscreen) by Jason Kottke: the pixel font
- [Bootix](https://github.com/Hacktix/Bootix): inspiration for the boot animation
