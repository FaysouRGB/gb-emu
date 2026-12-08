# FaysouRGB Game Boy Emulator

![FaysouRGB running in the browser](img/demo.gif)

A Game Boy (DMG) emulator written from scratch in Rust and compiled to WebAssembly. It runs in the browser on desktop and phones, with sound, battery saves and its own boot ROM.

**[Play it in your browser](https://faysourgb.github.io/gb-emu/)**

## Features

| Part       | What is emulated                                                                                         |
| ---------- | -------------------------------------------------------------------------------------------------------- |
| CPU        | Every SM83 instruction, with memory accesses timed to the cycle, the HALT bug and the OAM corruption bug |
| Graphics   | Background, window and sprites, OAM DMA                                                                  |
| Sound      | Both square channels (with sweep), the wave and noise channels, stereo mixing and a high-pass filter     |
| Cartridges | No MBC, MBC1, MBC2, MBC3 and MBC5, with battery saves kept in the browser                                |
| Boot       | A custom boot ROM with its own logo animation and chime, see [boot/](boot/README.md)                     |
| Web        | On-screen buttons with multi-touch, keyboard controls, full-screen on phones, installable as an app      |

## Controls

| Game Boy | Keyboard    |
| -------- | ----------- |
| D-pad    | Arrow keys  |
| A        | `X`         |
| B        | `Z`         |
| Start    | `Enter`     |
| Select   | `Backspace` |

On phones and tablets, use the on-screen buttons.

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
| `games/`                               | Bundled games, each with its licence |

## Building

You need [Rust](https://rustup.rs), [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/) and [Bun](https://bun.sh).

```sh
bun install
bun run build
bun run serve
```

Then open <http://localhost:8000>. `scripts/serve.sh` does all three steps.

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
