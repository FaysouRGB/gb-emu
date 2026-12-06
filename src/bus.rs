pub(crate) struct Bus {
    memory: Box<[u8]>,
    pub(crate) serial: Vec<u8>,
}

impl Bus {
    pub(crate) fn read(&self, address: u16) -> u8 {
        match address {
            0xFF44 => 0x90, // LY: pretend we're always in VBlank (no PPU yet)
            _ => self.memory[address as usize],
        }
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        if address == 0xFF02 && value == 0x81 {
            self.serial.push(self.memory[0xFF01]);
        }
        self.memory[address as usize] = value;
    }

    // TODO: move to a Cartridge once memory banking (MBC) is needed.
    pub(crate) fn load_rom(&mut self, rom: &[u8]) {
        let len = rom.len().min(self.memory.len());
        self.memory[..len].copy_from_slice(&rom[..len]);
    }
}

impl Default for Bus {
    fn default() -> Self {
        Self {
            memory: vec![0; 0x10000].into_boxed_slice(),
            serial: Vec::new(),
        }
    }
}
