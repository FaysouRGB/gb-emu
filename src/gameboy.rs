use crate::bus::Bus;
use crate::cpu::Cpu;

#[derive(Default)]
pub(crate) struct GameBoy {
    cpu: Cpu,
    bus: Bus,
}

impl GameBoy {
    pub(crate) fn load_rom(&mut self, rom: &[u8]) {
        self.bus.load_rom(rom);
    }

    pub(crate) fn step(&mut self) {
        let _cycles = self.cpu.step(&mut self.bus);
        // later: self.ppu.tick(_cycles, &mut self.bus);
        // later: self.timer.tick(_cycles, &mut self.bus);
    }
}
