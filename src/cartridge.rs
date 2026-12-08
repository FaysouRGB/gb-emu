#[derive(Default)]
enum Mbc {
    #[default]
    None,
    Mbc1 {
        rom_bank: u8,
        upper: u8,
        ram_enabled: bool,
        mode: bool,
    },
    /// 16 ROM banks and 512 half-bytes of RAM built into the chip.
    Mbc2 { rom_bank: u8, ram_enabled: bool },
    Mbc3 {
        rom_bank: u8,
        ram_bank: u8,
        ram_enabled: bool,
    },
    Mbc5 {
        rom_bank: u16,
        ram_bank: u8,
        ram_enabled: bool,
    },
}

#[derive(Default)]
pub(crate) struct Cartridge {
    rom: Vec<u8>,
    ram: Vec<u8>,
    mbc: Mbc,
    battery: bool,
}

impl Cartridge {
    pub(crate) fn new(rom: Vec<u8>) -> Self {
        let mbc = match rom[0x147] {
            0x00 => Mbc::None,
            0x01..=0x03 => Mbc::Mbc1 {
                rom_bank: 1,
                upper: 0,
                ram_enabled: false,
                mode: false,
            },
            0x05..=0x06 => Mbc::Mbc2 {
                rom_bank: 1,
                ram_enabled: false,
            },
            0x0F..=0x13 => Mbc::Mbc3 {
                rom_bank: 1,
                ram_bank: 0,
                ram_enabled: false,
            },
            0x19..=0x1E => Mbc::Mbc5 {
                rom_bank: 1,
                ram_bank: 0,
                ram_enabled: false,
            },
            other => panic!("Unsupported cartridge type 0x{other:02X}"),
        };

        let ram_size = match rom[0x149] {
            _ if matches!(mbc, Mbc::Mbc2 { .. }) => 512, // header says 0: the RAM is in the MBC
            0x02 => 0x2000,                              //   8 KB
            0x03 => 0x8000,                              //  32 KB (4 banks)
            0x04 => 0x20000,                             // 128 KB
            0x05 => 0x10000,                             //  64 KB
            _ => 0,
        };

        let battery = matches!(rom[0x147], 0x03 | 0x06 | 0x0F | 0x10 | 0x13 | 0x1B | 0x1E);

        Self {
            rom,
            ram: vec![0; ram_size],
            mbc,
            battery,
        }
    }

    pub(crate) fn title(&self) -> String {
        let title_bytes = &self.rom[0x134..=0x143];
        title_bytes
            .iter()
            .take_while(|&&b| b != 0)
            .map(|&b| b as char)
            .collect()
    }

    pub(crate) fn save_data(&self) -> Option<&[u8]> {
        (self.battery && !self.ram.is_empty()).then_some(&self.ram)
    }

    pub(crate) fn load_save(&mut self, data: &[u8]) {
        if data.len() == self.ram.len() {
            self.ram.copy_from_slice(data);
        }
    }

    fn low_bank(&self) -> usize {
        match self.mbc {
            Mbc::Mbc1 {
                upper, mode: true, ..
            } => (upper as usize) << 5,
            _ => 0,
        }
    }

    fn high_bank(&self) -> usize {
        match self.mbc {
            Mbc::None => 1,
            Mbc::Mbc1 {
                rom_bank, upper, ..
            } => ((upper as usize) << 5) | rom_bank as usize,
            Mbc::Mbc2 { rom_bank, .. } | Mbc::Mbc3 { rom_bank, .. } => rom_bank as usize,
            Mbc::Mbc5 { rom_bank, .. } => rom_bank as usize,
        }
    }

    fn ram_index(&self, address: u16) -> Option<usize> {
        let bank = match self.mbc {
            Mbc::None => return None,
            Mbc::Mbc1 {
                ram_enabled: false, ..
            }
            | Mbc::Mbc2 {
                ram_enabled: false, ..
            }
            | Mbc::Mbc3 {
                ram_enabled: false, ..
            } => return None,
            Mbc::Mbc2 { .. } => 0,
            Mbc::Mbc1 { upper, mode, .. } => {
                if mode {
                    upper as usize
                } else {
                    0
                }
            }
            Mbc::Mbc3 { ram_bank, .. } if ram_bank <= 3 => ram_bank as usize,
            Mbc::Mbc3 { .. }
            | Mbc::Mbc5 {
                ram_enabled: false, ..
            } => return None,
            Mbc::Mbc5 { ram_bank, .. } => ram_bank as usize,
        };
        let index = bank * 0x2000 + (address - 0xA000) as usize;
        // Unconnected address lines: banks and addresses past the end wrap around.
        // (This is also what makes MBC2's 512 bytes repeat across A000-BFFF.)
        (!self.ram.is_empty()).then(|| index % self.ram.len())
    }

    /// Bank numbers wider than the ROM wrap, because the extra bank bits go nowhere.
    fn rom_index(&self, bank: usize, offset: usize) -> usize {
        let banks = (self.rom.len() / 0x4000).max(1);
        (bank % banks) * 0x4000 + offset
    }

    fn is_mbc2(&self) -> bool {
        matches!(self.mbc, Mbc::Mbc2 { .. })
    }

    pub(crate) fn read(&self, address: u16) -> u8 {
        let a = address as usize;
        let index = match address {
            0x0000..=0x3FFF => self.rom_index(self.low_bank(), a),
            0x4000..=0x7FFF => self.rom_index(self.high_bank(), a - 0x4000),
            0xA000..=0xBFFF => {
                let Some(i) = self.ram_index(address) else {
                    return 0xFF;
                };
                // MBC2 RAM is 4 bits wide: the upper nibble isn't wired and reads as 1s.
                return if self.is_mbc2() {
                    self.ram[i] | 0xF0
                } else {
                    self.ram[i]
                };
            }
            _ => unreachable!(),
        };
        self.rom.get(index).copied().unwrap_or(0xFF)
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        if let 0xA000..=0xBFFF = address {
            if let Some(i) = self.ram_index(address) {
                self.ram[i] = if self.is_mbc2() { value & 0x0F } else { value };
            }
            return;
        }

        match &mut self.mbc {
            Mbc::None => {}
            Mbc::Mbc1 {
                rom_bank,
                upper,
                ram_enabled,
                mode,
            } => match address {
                0x0000..=0x1FFF => *ram_enabled = value & 0x0F == 0x0A,
                0x2000..=0x3FFF => *rom_bank = (value & 0x1F).max(1),
                0x4000..=0x5FFF => *upper = value & 0x03,
                _ => *mode = value & 0x01 != 0,
            },
            // One register range: address bit 8 picks RAM enable (0) or ROM bank (1).
            Mbc::Mbc2 {
                rom_bank,
                ram_enabled,
            } => match address {
                0x0000..=0x3FFF if address & 0x100 == 0 => *ram_enabled = value & 0x0F == 0x0A,
                0x0000..=0x3FFF => *rom_bank = (value & 0x0F).max(1),
                _ => {}
            },
            Mbc::Mbc3 {
                rom_bank,
                ram_bank,
                ram_enabled,
            } => match address {
                0x0000..=0x1FFF => *ram_enabled = value & 0x0F == 0x0A,
                0x2000..=0x3FFF => *rom_bank = (value & 0x7F).max(1),
                0x4000..=0x5FFF => *ram_bank = value,
                _ => {}
            },
            Mbc::Mbc5 {
                rom_bank,
                ram_bank,
                ram_enabled,
            } => match address {
                0x0000..=0x1FFF => *ram_enabled = value & 0x0F == 0x0A,
                0x2000..=0x2FFF => *rom_bank = (*rom_bank & 0x100) | value as u16,
                0x3000..=0x3FFF => *rom_bank = (*rom_bank & 0xFF) | ((value as u16 & 1) << 8),
                0x4000..=0x5FFF => *ram_bank = value & 0x0F,
                _ => {}
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Cartridge;

    /// A ROM of `banks` 16 KB banks whose first byte is the bank number.
    fn rom(cart_type: u8, banks: usize) -> Cartridge {
        let mut rom = vec![0; banks * 0x4000];
        for bank in 0..banks {
            rom[bank * 0x4000] = bank as u8;
        }
        rom[0x147] = cart_type;
        Cartridge::new(rom)
    }

    #[test]
    fn mbc5_selects_bank_zero_and_nine_bit_banks() {
        let mut cart = rom(0x19, 512);
        cart.write(0x2000, 0);
        assert_eq!(cart.read(0x4000), 0); // bank 0 is allowed in the switchable slot
        cart.write(0x2000, 0x05);
        cart.write(0x3000, 1);
        assert_eq!(cart.read(0x4000), 0x05); // bank 0x105: its first byte is 0x105 as u8
    }

    #[test]
    fn rom_bank_wraps_to_rom_size() {
        let mut cart = rom(0x19, 4);
        cart.write(0x2000, 6);
        assert_eq!(cart.read(0x4000), 2);
    }

    #[test]
    fn mbc2_ram_is_four_bits_and_echoes() {
        let mut cart = rom(0x05, 4);
        cart.write(0xA000, 0xAB);
        assert_eq!(cart.read(0xA000), 0xFF); // RAM still disabled
        cart.write(0x0000, 0x0A); // address bit 8 clear: RAM enable
        cart.write(0xA000, 0xAB);
        assert_eq!(cart.read(0xA000), 0xFB);
        assert_eq!(cart.read(0xA200), 0xFB); // 512 bytes repeat across A000-BFFF
    }

    #[test]
    fn mbc2_bank_register_needs_address_bit_8() {
        let mut cart = rom(0x05, 16);
        cart.write(0x2100, 3);
        assert_eq!(cart.read(0x4000), 3);
        cart.write(0x2000, 7); // bit 8 clear: this is the RAM enable register
        assert_eq!(cart.read(0x4000), 3);
        cart.write(0x2100, 0);
        assert_eq!(cart.read(0x4000), 1); // bank 0 maps to 1
    }
}
