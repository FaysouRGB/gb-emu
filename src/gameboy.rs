use crate::Button;
use crate::bus::Bus;
use crate::cpu::Cpu;

pub(crate) struct GameBoy {
    cpu: Cpu,
    bus: Bus,
}

impl Default for GameBoy {
    fn default() -> Self {
        Self {
            cpu: Cpu::default(),
            bus: Bus::default(),
        }
    }
}

impl GameBoy {
    pub(crate) fn load_rom(&mut self, rom: &[u8]) {
        self.bus.load_rom(rom);
    }

    pub(crate) fn set_sample_rate(&mut self, rate: u32) {
        self.bus.set_sample_rate(rate);
    }

    pub(crate) fn take_samples(&mut self) -> Vec<f32> {
        self.bus.take_samples()
    }

    pub(crate) fn save_data(&self) -> Option<&[u8]> {
        self.bus.save_data()
    }
    pub(crate) fn load_save(&mut self, data: &[u8]) {
        self.bus.load_save(data)
    }

    pub(crate) fn title(&self) -> String {
        self.bus.title()
    }

    pub(crate) fn set_button(&mut self, button: Button, pressed: bool) {
        self.bus.set_button(button, pressed);
    }

    pub(crate) fn step(&mut self) -> u8 {
        self.cpu.step(&mut self.bus)
    }

    pub(crate) fn run_frame(&mut self) {
        let mut cycles = 0u32;
        while cycles < 70224 {
            cycles += self.step() as u32;
        }
    }

    pub(crate) fn framebuffer(&self) -> &[u8] {
        self.bus.framebuffer()
    }

    pub(crate) fn serial(&self) -> &[u8] {
        &self.bus.serial
    }
}
