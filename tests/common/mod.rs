use gb_emu::Emulator;
use std::path::Path;

pub fn load(path: &str) -> Emulator {
    let full = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(path);
    let rom = std::fs::read(&full).unwrap_or_else(|e| panic!("can't read {}: {e}", full.display()));
    let mut emu = Emulator::new();
    emu.load_rom(&rom)
        .unwrap_or_else(|e| panic!("can't load {}: {e}", full.display()));
    emu
}
