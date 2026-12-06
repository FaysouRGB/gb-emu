#![allow(dead_code)]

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
}

impl Cpu {
    pub(crate) fn step(&mut self, bus: &mut Bus) -> u8 {
        if self.halted {
            return 4;
        }

        let opcode_address = self.pc;
        let opcode = self.fetch_u8(bus);

        let instruction = if opcode == 0xCB {
            let cb_opcode = self.fetch_u8(bus);
            Instruction::decode_cb(cb_opcode).unwrap_or_else(|| {
                panic!("Unknown instruction 0xCB 0x{cb_opcode:02X} at 0x{opcode_address:04X}")
            })
        } else {
            Instruction::decode(opcode).unwrap_or_else(|| {
                panic!("Unknown instruction 0x{opcode:02X} at 0x{opcode_address:04X}")
            })
        };

        self.execute(instruction, bus)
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
