pub(crate) struct Bus {
    memory: Box<[u8]>,
}

impl Bus {
    pub(crate) fn read(&self, address: u16) -> u8 {
        self.memory[address as usize]
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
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
        }
    }
}
