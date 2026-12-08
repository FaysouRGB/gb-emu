use crate::Button;
use crate::Error;
use crate::bus::Bus;
use crate::cpu::Cpu;

const CYCLES_PER_FRAME: u32 = 70224;

#[derive(Default)]
pub(crate) struct GameBoy {
    cpu: Cpu,
    bus: Bus,
}

impl GameBoy {
    pub(crate) fn load_rom(&mut self, rom: &[u8]) -> Result<(), Error> {
        self.bus.load_rom(rom)
    }

    pub(crate) fn title(&self) -> String {
        self.bus.title()
    }

    pub(crate) fn save_data(&self) -> Option<&[u8]> {
        self.bus.save_data()
    }

    pub(crate) fn load_save(&mut self, data: &[u8]) {
        self.bus.load_save(data)
    }

    pub(crate) fn set_button(&mut self, button: Button, pressed: bool) {
        self.bus.set_button(button, pressed);
    }

    pub(crate) fn run_frame(&mut self) -> Result<(), Error> {
        let mut cycles = 0;
        while cycles < CYCLES_PER_FRAME {
            cycles += self.step()? as u32;
        }
        Ok(())
    }

    pub(crate) fn step(&mut self) -> Result<u8, Error> {
        self.cpu.step(&mut self.bus)
    }

    pub(crate) fn framebuffer(&self) -> &[u8] {
        self.bus.framebuffer()
    }

    pub(crate) fn set_sample_rate(&mut self, rate: u32) {
        self.bus.set_sample_rate(rate);
    }

    pub(crate) fn take_samples(&mut self) -> Vec<f32> {
        self.bus.take_samples()
    }

    pub(crate) fn serial(&self) -> &[u8] {
        &self.bus.serial
    }
}
