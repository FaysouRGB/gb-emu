mod bus;
mod cpu;

use cpu::Cpu;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Emulator {
    cpu: Cpu,
}

#[wasm_bindgen]
impl Emulator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            cpu: Cpu::default(),
        }
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        self.cpu.load_rom(rom);
    }

    pub fn step(&mut self) {
        self.cpu.step();
    }
}

#[wasm_bindgen]
pub fn greet() -> String {
    "Hello from Rust!".into()
}
