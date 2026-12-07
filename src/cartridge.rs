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
    Mbc3 {
        rom_bank: u8,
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
            0x0F..=0x13 => Mbc::Mbc3 {
                rom_bank: 1,
                ram_bank: 0,
                ram_enabled: false,
            },
            other => panic!("Unsupported cartridge type 0x{other:02X}"),
        };

        let ram_size = match rom[0x149] {
            0x02 => 0x2000,  //   8 KB
            0x03 => 0x8000,  //  32 KB (4 banks)
            0x04 => 0x20000, // 128 KB
            0x05 => 0x10000, //  64 KB
            _ => 0,
        };

        let battery = matches!(rom[0x147], 0x03 | 0x0F | 0x10 | 0x13);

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
            Mbc::Mbc3 { rom_bank, .. } => rom_bank as usize,
        }
    }

    fn ram_index(&self, address: u16) -> Option<usize> {
        let bank = match self.mbc {
            Mbc::None => return None,
            Mbc::Mbc1 {
                ram_enabled: false, ..
            }
            | Mbc::Mbc3 {
                ram_enabled: false, ..
            } => return None,
            Mbc::Mbc1 { upper, mode, .. } => {
                if mode {
                    upper as usize
                } else {
                    0
                }
            }
            Mbc::Mbc3 { ram_bank, .. } if ram_bank <= 3 => ram_bank as usize,
            Mbc::Mbc3 { .. } => return None,
        };
        let index = bank * 0x2000 + (address - 0xA000) as usize;
        (index < self.ram.len()).then_some(index)
    }

    pub(crate) fn read(&self, address: u16) -> u8 {
        let a = address as usize;
        let index = match address {
            0x0000..=0x3FFF => self.low_bank() * 0x4000 + a,
            0x4000..=0x7FFF => self.high_bank() * 0x4000 + (a - 0x4000),
            0xA000..=0xBFFF => return self.ram_index(address).map_or(0xFF, |i| self.ram[i]),
            _ => unreachable!(),
        };
        self.rom.get(index).copied().unwrap_or(0xFF)
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        if let 0xA000..=0xBFFF = address {
            if let Some(i) = self.ram_index(address) {
                self.ram[i] = value;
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
        }
    }
}
