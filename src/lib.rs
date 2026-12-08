mod apu;
mod bus;
mod cartridge;
mod cpu;
mod error;
mod gameboy;
mod joypad;
mod ppu;
mod timer;

use gameboy::GameBoy;
use wasm_bindgen::prelude::*;

pub use error::Error;
pub use joypad::Button;

#[wasm_bindgen]
pub struct Emulator {
    gameboy: GameBoy,
}

#[wasm_bindgen]
impl Emulator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        console_error_panic_hook::set_once();
        Self {
            gameboy: GameBoy::default(),
        }
    }

    pub fn title(&self) -> String {
        self.gameboy.title()
    }

    pub fn set_sample_rate(&mut self, rate: u32) {
        self.gameboy.set_sample_rate(rate);
    }

    pub fn take_samples(&mut self) -> Vec<f32> {
        self.gameboy.take_samples()
    }

    pub fn save_data(&self) -> Option<Vec<u8>> {
        self.gameboy.save_data().map(|ram| ram.to_vec())
    }

    pub fn load_save(&mut self, data: &[u8]) {
        self.gameboy.load_save(data);
    }

    pub fn press(&mut self, button: Button) {
        self.gameboy.set_button(button, true);
    }

    pub fn release(&mut self, button: Button) {
        self.gameboy.set_button(button, false);
    }

    pub fn run_frame(&mut self) -> Result<(), Error> {
        self.gameboy.run_frame()
    }

    pub fn frame_rgba(&self) -> Vec<u8> {
        // Lightest (shade 0) to darkest (shade 3).
        const COLORS: [[u8; 4]; 4] = [
            [0xF2, 0xD5, 0xC2, 0xFF],
            [0xD9, 0x82, 0x57, 0xFF],
            [0xAD, 0x34, 0x50, 0xFF],
            [0x54, 0x12, 0x30, 0xFF],
        ];
        self.gameboy
            .framebuffer()
            .iter()
            .flat_map(|&shade| COLORS[shade as usize])
            .collect()
    }

    pub fn load_rom(&mut self, rom: &[u8]) -> Result<(), Error> {
        self.gameboy.load_rom(rom)
    }

    pub fn step(&mut self) -> Result<(), Error> {
        self.gameboy.step().map(|_| ())
    }

    pub fn serial_output(&self) -> String {
        String::from_utf8_lossy(self.gameboy.serial()).into_owned()
    }
}

impl From<Error> for JsValue {
    fn from(error: Error) -> Self {
        JsError::new(&error.to_string()).into()
    }
}

impl Default for Emulator {
    fn default() -> Self {
        Self::new()
    }
}
