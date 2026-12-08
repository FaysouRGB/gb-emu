# FaysouRGB Boot ROM

![Boot animation](img/boot.gif)

A from-scratch replacement for the Game Boy (DMG) boot ROM written in SM83 assembly. Unlike the original it does not check the cartridge's Nintendo logo, so every ROM boots.

## Files

| File | Contents |
|---|---|
| `boot.asm` | The boot program |
| `logo.inc` | Logo tile data |
| `hardware.inc` | Names for the hardware registers and addresses used (`rLCDC`, `rSCX`, …) |
| `build.sh` | Assembles `boot.asm` into `boot.bin` |
| `boot.bin` | The 256-byte ROM image |

## Building

You need [RGBDS](https://rgbds.gbdev.io/install), the standard Game Boy assembler:

```sh
brew install rgbds   # macOS
```

Then, from anywhere:

```sh
boot/build.sh
```

This produces `boot/boot.bin`. Rebuild the emulator afterwards to embed the new version.

## Size budget

The boot ROM is mapped at `$0000–$00FF`, and its last two bytes (`$00FE–$00FF`) are the hand-off instruction. That leaves 254 bytes for everything else.

## Credits

The fade-in and spring-like swing are inspired by [Bootix](https://github.com/Hacktix/Bootix), an open-source (CC0) DMG boot ROM. The code here is written from scratch.
