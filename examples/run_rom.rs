use gb_emu::Emulator;

fn main() {
    let path = std::env::args().nth(1).expect("usage: run_rom <file.gb>");
    let rom = std::fs::read(&path).expect("can't read ROM");
    let mut emu = Emulator::new();
    emu.load_rom(&rom);

    for i in 0..100_000_000u64 {
        emu.step();
        if i % 100_000 == 0 {
            let out = emu.serial_output();
            if out.contains("Passed") || out.contains("Failed") {
                println!("{out}");
                return;
            }
        }
    }

    println!("TIMEOUT. Output so far:\n{}", emu.serial_output());
}
