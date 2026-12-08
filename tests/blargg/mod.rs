use crate::common::load;
use gb_emu::Emulator;

macro_rules! blargg_tests {
    ($($(#[$attr:meta])* $name:ident => $path:literal),* $(,)?) => {
        $(
            #[test]
            $(#[$attr])*
            fn $name() {
                run_blargg($path);
            }
        )*
    };
}

fn run_blargg(path: &str) {
    let mut emu = load(path);
    for _ in 0..60 * 60 {
        // give up after 60 emulated seconds
        emu.run_frame();
        match result(&emu) {
            Some(Ok(())) => return,
            Some(Err(out)) => panic!("{path} failed:\n{out}"),
            None => {}
        }
    }
    panic!("{path} timed out:\n{}", emu.serial_output());
}

fn result(emu: &Emulator) -> Option<Result<(), String>> {
    let out = emu.serial_output();
    if out.contains("Passed") {
        return Some(Ok(()));
    }
    if out.contains("Failed") {
        return Some(Err(out));
    }
    // Cartridges with RAM report at $A000: status, then signature DE B0 61, then text.
    let ram = emu.save_data()?;
    if ram.get(1..4) != Some(&[0xDE, 0xB0, 0x61]) || ram[0] == 0x80 {
        return None;
    }
    let text = ram[4..]
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| b as char)
        .collect();
    Some(if ram[0] == 0 { Ok(()) } else { Err(text) })
}

blargg_tests! {
    cpu_instrs   => "blargg/roms/cpu_instrs.gb",
    instr_timing => "blargg/roms/instr_timing.gb",
    mem_timing_1 => "blargg/roms/mem_timing_1.gb",
    mem_timing_2 => "blargg/roms/mem_timing_2.gb",
    #[ignore = "OAM corruption bug not emulated"]
    oam_bug      => "blargg/roms/oam_bug.gb",
    #[ignore = "no APU yet"]
    dmg_sound    => "blargg/roms/dmg_sound.gb",
}
