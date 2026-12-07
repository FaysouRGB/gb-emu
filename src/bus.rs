use crate::{ppu::Ppu, timer::Timer};

/// Memory map:
///   0000–7FFF  cartridge ROM
///   8000–9FFF  VRAM            (moves into the PPU later)
///   A000–BFFF  cartridge RAM
///   C000–DFFF  work RAM
///   E000–FDFF  echo of C000–DDFF
///   FE00–FE9F  OAM (sprites)   (moves into the PPU later)
///   FEA0–FEFF  unusable
///   FF00–FF7F  I/O registers
///   FF80–FFFE  high RAM
///   FFFF       IE
pub(crate) struct Bus {
    rom: Vec<u8>,
    vram: [u8; 0x2000],
    eram: [u8; 0x2000],
    wram: [u8; 0x2000],
    oam: [u8; 0xA0],
    io: [u8; 0x80],
    hram: [u8; 0x7F],
    ie: u8,
    if_: u8,
    timer: Timer,
    ppu: Ppu,
    pub(crate) serial: Vec<u8>,
}

impl Bus {
    pub(crate) fn read(&self, address: u16) -> u8 {
        let a = address as usize;
        match address {
            0x0000..=0x7FFF => self.rom.get(a).copied().unwrap_or(0xFF),
            0x8000..=0x9FFF => self.vram[a - 0x8000],
            0xA000..=0xBFFF => self.eram[a - 0xA000],
            0xC000..=0xDFFF => self.wram[a - 0xC000],
            0xE000..=0xFDFF => self.wram[a - 0xE000],
            0xFE00..=0xFE9F => self.oam[a - 0xFE00],
            0xFEA0..=0xFEFF => 0xFF,
            0xFF04..=0xFF07 => self.timer.read(address),
            0xFF40..=0xFF45 | 0xFF47..=0xFF4B => self.ppu.read(address),
            0xFF0F => self.if_ | 0xE0,
            0xFF00..=0xFF7F => self.io[a - 0xFF00],
            0xFF80..=0xFFFE => self.hram[a - 0xFF80],
            0xFFFF => self.ie,
        }
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        let a = address as usize;
        match address {
            0x0000..=0x7FFF => {} // ROM is read-only (later: MBC bank switching)
            0x8000..=0x9FFF => self.vram[a - 0x8000] = value,
            0xA000..=0xBFFF => self.eram[a - 0xA000] = value,
            0xC000..=0xDFFF => self.wram[a - 0xC000] = value,
            0xE000..=0xFDFF => self.wram[a - 0xE000] = value,
            0xFE00..=0xFE9F => self.oam[a - 0xFE00] = value,
            0xFEA0..=0xFEFF => {}
            0xFF04..=0xFF07 => self.timer.write(address, value),
            0xFF40..=0xFF45 | 0xFF47..=0xFF4B => self.ppu.write(address, value),
            0xFF0F => self.if_ = value & 0x1F,
            0xFF00..=0xFF7F => {
                if address == 0xFF02 && value == 0x81 {
                    self.serial.push(self.io[0x01]);
                }
                self.io[a - 0xFF00] = value;
            }
            0xFF80..=0xFFFE => self.hram[a - 0xFF80] = value,
            0xFFFF => self.ie = value,
        }
    }

    pub(crate) fn tick(&mut self, cycles: u8) {
        if self.timer.tick(cycles) {
            self.request_interrupt(2);
        }
        if self.ppu.tick(cycles) {
            self.request_interrupt(0);
        }
    }

    pub(crate) fn pending_interrupts(&self) -> u8 {
        self.ie & self.if_ & 0x1F
    }

    pub(crate) fn request_interrupt(&mut self, bit: u8) {
        self.if_ |= 1 << bit;
    }

    pub(crate) fn clear_interrupt(&mut self, bit: u8) {
        self.if_ &= !(1 << bit);
    }

    // TODO: move to a Cartridge once memory banking (MBC) is needed.
    pub(crate) fn load_rom(&mut self, rom: &[u8]) {
        self.rom = rom.to_vec();
    }
}

impl Default for Bus {
    fn default() -> Self {
        Self {
            rom: Vec::new(),
            vram: [0; 0x2000],
            eram: [0; 0x2000],
            wram: [0; 0x2000],
            oam: [0; 0xA0],
            io: [0; 0x80],
            hram: [0; 0x7F],
            ie: 0,
            if_: 0,
            timer: Timer::default(),
            ppu: Ppu::default(),
            serial: Vec::new(),
        }
    }
}
