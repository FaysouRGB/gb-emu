use crate::bus::Bus;
use crate::cpu::Cpu;

pub(crate) struct GameBoy {
    cpu: Cpu,
    bus: Bus,
}

impl Default for GameBoy {
    fn default() -> Self {
        Self {
            cpu: Cpu::post_boot(),
            bus: Bus::default(),
        }
    }
}

impl GameBoy {
    pub(crate) fn load_rom(&mut self, rom: &[u8]) {
        self.bus.load_rom(rom);
    }

    pub(crate) fn step(&mut self) {
        let cycles = self.cpu.step(&mut self.bus);
        self.bus.tick(cycles);
        // later: self.ppu.tick(_cycles, &mut self.bus);
        // later: self.timer.tick(_cycles, &mut self.bus);
    }

    pub(crate) fn serial(&self) -> &[u8] {
        &self.bus.serial
    }
}
