pub(crate) struct MemoryBus {
    memory: Box<[u8]>,
}

impl MemoryBus {
    pub(crate) fn read_byte(&self, address: u16) -> u8 {
        self.memory[address as usize]
    }

    pub(crate) fn write_byte(&mut self, address: u16, value: u8) {
        self.memory[address as usize] = value;
    }
}

impl Default for MemoryBus {
    fn default() -> Self {
        Self {
            memory: vec![0; 0x10000].into_boxed_slice(),
        }
    }
}
