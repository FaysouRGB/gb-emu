mod bus;
mod cpu;
mod gameboy;
mod ppu;
mod timer;

use gameboy::GameBoy;
use wasm_bindgen::prelude::*;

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

    pub fn load_rom(&mut self, rom: &[u8]) {
        self.gameboy.load_rom(rom);
    }

    pub fn step(&mut self) {
        self.gameboy.step();
    }

    pub fn serial_output(&self) -> String {
        String::from_utf8_lossy(self.gameboy.serial()).into_owned()
    }
}

impl Default for Emulator {
    fn default() -> Self {
        Self::new()
    }
}
