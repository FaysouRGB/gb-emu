mod alu;
mod execute;
mod instruction;
mod registers;

use crate::bus::Bus;
use instruction::Instruction;
use registers::Registers;

#[derive(Default)]
pub(crate) struct Cpu {
    registers: Registers,
    pc: u16,
    sp: u16,
    halted: bool,
    halt_bug: bool,
    ime: bool,
    ei_delay: bool,
}

impl Cpu {
    pub(crate) fn post_boot() -> Self {
        let mut cpu = Cpu::default();
        cpu.registers.set_af(0x01B0);
        cpu.registers.set_bc(0x0013);
        cpu.registers.set_de(0x00D8);
        cpu.registers.set_hl(0x014D);
        cpu.sp = 0xFFFE;
        cpu.pc = 0x0100;
        cpu
    }

    pub(crate) fn step(&mut self, bus: &mut Bus) -> u8 {
        let pending = bus.pending_interrupts();
        let mut walk_cycles = 0;
        if self.halted {
            if pending == 0 {
                return 4;
            }
            self.halted = false;
            walk_cycles = 4;
        }

        if self.ime && pending != 0 {
            return self.service_interrupt(pending, bus) + walk_cycles;
        }

        let ei_was_pending = std::mem::take(&mut self.ei_delay);

        let opcode_address = self.pc;
        let opcode = self.fetch_u8(bus);
        if std::mem::take(&mut self.halt_bug) {
            self.pc = self.pc.wrapping_sub(1);
        }

        let instruction = if opcode == 0xCB {
            let cb_opcode = self.fetch_u8(bus);
            Instruction::decode_cb(cb_opcode)
        } else {
            Instruction::decode(opcode).unwrap_or_else(|| {
                panic!("Unknown instruction 0x{opcode:02X} at 0x{opcode_address:04X}")
            })
        };

        let cycles = self.execute(instruction, bus);
        if ei_was_pending && instruction != Instruction::Di {
            self.ime = true;
        }
        cycles
    }

    fn fetch_u8(&mut self, bus: &Bus) -> u8 {
        let byte = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }

    fn fetch_u16(&mut self, bus: &Bus) -> u16 {
        let lo = self.fetch_u8(bus);
        let hi = self.fetch_u8(bus);
        u16::from_le_bytes([lo, hi])
    }
}
