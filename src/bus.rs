use crate::Error;
use crate::{
    Button, apu::Apu, cartridge::Cartridge, joypad::Joypad, ppu::OamBug, ppu::Ppu, timer::Timer,
};

const BOOT_ROM: &[u8; 256] = include_bytes!("../boot/boot.bin");

/// Memory map:
///   0000–00FF  boot ROM, until FF50 is written
///   0000–7FFF  cartridge ROM
///   8000–9FFF  video RAM
///   A000–BFFF  cartridge RAM
///   C000–DFFF  work RAM
///   E000–FDFF  echo of C000–DDFF
///   FE00–FE9F  OAM
///   FEA0–FEFF  unusable
///   FF00–FF7F  I/O registers
///   FF80–FFFE  high RAM
///   FFFF       IE
pub(crate) struct Bus {
    boot_enabled: bool,
    cartridge: Cartridge,
    wram: [u8; 0x2000],
    hram: [u8; 0x7F],
    io: [u8; 0x80],
    ie: u8,
    if_: u8,
    joypad: Joypad,
    timer: Timer,
    apu: Apu,
    ppu: Ppu,
    pub(crate) serial: Vec<u8>,
}

impl Default for Bus {
    fn default() -> Self {
        Self {
            boot_enabled: true,
            cartridge: Cartridge::default(),
            wram: [0; 0x2000],
            hram: [0; 0x7F],
            io: [0; 0x80],
            ie: 0,
            if_: 0,
            joypad: Joypad::default(),
            timer: Timer::default(),
            apu: Apu::default(),
            ppu: Ppu::default(),
            serial: Vec::new(),
        }
    }
}

impl Bus {
    pub(crate) fn load_rom(&mut self, rom: &[u8]) -> Result<(), Error> {
        self.cartridge = Cartridge::new(rom.to_vec())?;
        Ok(())
    }

    pub(crate) fn title(&self) -> String {
        self.cartridge.title()
    }

    pub(crate) fn save_data(&self) -> Option<&[u8]> {
        self.cartridge.save_data()
    }

    pub(crate) fn load_save(&mut self, data: &[u8]) {
        self.cartridge.load_save(data)
    }

    pub(crate) fn read(&self, address: u16) -> u8 {
        let a = address as usize;
        match address {
            0x0000..=0x00FF if self.boot_enabled => BOOT_ROM[a],
            0x0000..=0x7FFF => self.cartridge.read(address),
            0x8000..=0x9FFF => self.ppu.read(address),
            0xA000..=0xBFFF => self.cartridge.read(address),
            0xC000..=0xDFFF => self.wram[a - 0xC000],
            0xE000..=0xFDFF => self.wram[a - 0xE000],
            0xFE00..=0xFE9F => self.ppu.read(address),
            0xFEA0..=0xFEFF => 0xFF,
            0xFF00 => self.joypad.read(),
            0xFF04..=0xFF07 => self.timer.read(address),
            0xFF0F => self.if_ | 0xE0,
            0xFF10..=0xFF3F => self.apu.read(address),
            0xFF40..=0xFF45 | 0xFF47..=0xFF4B => self.ppu.read(address),
            0xFF01..=0xFF7F => self.io[a - 0xFF00],
            0xFF80..=0xFFFE => self.hram[a - 0xFF80],
            0xFFFF => self.ie,
        }
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        let a = address as usize;
        match address {
            0x0000..=0x7FFF => self.cartridge.write(address, value),
            0x8000..=0x9FFF => self.ppu.write(address, value),
            0xA000..=0xBFFF => self.cartridge.write(address, value),
            0xC000..=0xDFFF => self.wram[a - 0xC000] = value,
            0xE000..=0xFDFF => self.wram[a - 0xE000] = value,
            0xFE00..=0xFE9F => self.ppu.write(address, value),
            0xFEA0..=0xFEFF => {}
            0xFF00 => self.joypad.write(value),
            0xFF02 => {
                if value == 0x81 {
                    self.serial.push(self.io[0x01]);
                }
                self.io[0x02] = value;
            }
            0xFF04..=0xFF07 => {
                let before = self.timer.div_apu_bit();
                self.timer.write(address, value);
                if before && !self.timer.div_apu_bit() {
                    self.apu.clock_frame_sequencer();
                }
            }
            0xFF0F => self.if_ = value & 0x1F,
            0xFF10..=0xFF3F => self.apu.write(address, value),
            0xFF40..=0xFF45 => self.ppu.write(address, value),
            0xFF46 => {
                self.io[0x46] = value;
                self.oam_dma(value);
            }
            0xFF47..=0xFF4B => self.ppu.write(address, value),
            0xFF50 => self.boot_enabled = false,
            0xFF01..=0xFF7F => self.io[a - 0xFF00] = value,
            0xFF80..=0xFFFE => self.hram[a - 0xFF80] = value,
            0xFFFF => self.ie = value,
        }
    }

    pub(crate) fn oam_bug(&mut self, address: u16, kind: OamBug) {
        if (0xFE00..=0xFEFF).contains(&address) {
            self.ppu.oam_bug(kind);
        }
    }

    pub(crate) fn tick(&mut self, cycles: u8) {
        let before = self.timer.div_apu_bit();
        if self.timer.tick(cycles) {
            self.request_interrupt(2);
        }
        if before && !self.timer.div_apu_bit() {
            self.apu.clock_frame_sequencer();
        }
        self.apu.tick(cycles);
        self.if_ |= self.ppu.tick(cycles);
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

    pub(crate) fn set_button(&mut self, button: Button, pressed: bool) {
        if self.joypad.set(button, pressed) {
            self.request_interrupt(4);
        }
    }

    pub(crate) fn framebuffer(&self) -> &[u8] {
        self.ppu.framebuffer()
    }

    pub(crate) fn set_sample_rate(&mut self, rate: u32) {
        self.apu.set_sample_rate(rate);
    }

    pub(crate) fn take_samples(&mut self) -> Vec<f32> {
        self.apu.take_samples()
    }

    fn oam_dma(&mut self, page: u8) {
        let source = (page as u16) << 8;
        for i in 0..0xA0 {
            let byte = self.read(source + i);
            self.ppu.write(0xFE00 + i, byte);
        }
    }
}
