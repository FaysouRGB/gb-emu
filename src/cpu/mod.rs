mod instruction;
mod registers;

use crate::bus::MemoryBus;
use instruction::{Instruction, JumpTest, Reg8};
use registers::Registers;

#[derive(Default)]
pub(super) struct Cpu {
    registers: Registers,
    pc: u16,
    bus: MemoryBus,
}

impl Cpu {
    pub(super) fn load_rom(&mut self, rom: &[u8]) {
        for (i, &byte) in rom.iter().enumerate() {
            self.bus.write_byte(i as u16, byte);
        }
    }

    pub(super) fn step(&mut self) {
        let mut instruction_byte = self.bus.read_byte(self.pc);
        let prefixed = instruction_byte == 0xCB;
        if prefixed {
            instruction_byte = self.bus.read_byte(self.pc.wrapping_add(1));
        }

        let next_pc = if let Some(instruction) = Instruction::from_byte(instruction_byte, prefixed)
        {
            self.execute(instruction)
        } else {
            let description = if prefixed {
                format!("0xCB 0x{:02X}", instruction_byte)
            } else {
                format!("0x{:02X}", instruction_byte)
            };
            panic!(
                "Unknown instruction at PC=0x{:04X}: {}",
                self.pc, description
            );
        };

        self.pc = next_pc;
    }

    fn execute(&mut self, instruction: Instruction) -> u16 {
        match instruction {
            Instruction::Add(target) => {
                let value = self.read_reg8(target);
                self.registers.a = self.add(value);
                self.pc.wrapping_add(1)
            }
            Instruction::Jp(test) => {
                if self.condition_met(test) {
                    self.read_u16_at(self.pc.wrapping_add(1))
                } else {
                    self.pc.wrapping_add(3)
                }
            }
            Instruction::JpHl => self.registers.get_hl(),
        }
    }

    fn read_u16_at(&self, address: u16) -> u16 {
        let lo = self.bus.read_byte(address);
        let hi = self.bus.read_byte(address.wrapping_add(1));
        u16::from_le_bytes([lo, hi])
    }

    fn condition_met(&self, test: JumpTest) -> bool {
        let f = self.registers.f;
        match test {
            JumpTest::NotZero => !f.z,
            JumpTest::Zero => f.z,
            JumpTest::NotCarry => !f.c,
            JumpTest::Carry => f.c,
            JumpTest::Always => true,
        }
    }

    fn add(&mut self, value: u8) -> u8 {
        let (new_value, did_overflow) = self.registers.a.overflowing_add(value);
        self.registers.f.z = new_value == 0;
        self.registers.f.n = false;
        self.registers.f.h = (self.registers.a & 0x0F) + (value & 0x0F) > 0x0F;
        self.registers.f.c = did_overflow;
        new_value
    }

    fn read_reg8(&self, reg: Reg8) -> u8 {
        match reg {
            Reg8::B => self.registers.b,
            Reg8::C => self.registers.c,
            Reg8::D => self.registers.d,
            Reg8::E => self.registers.e,
            Reg8::H => self.registers.h,
            Reg8::L => self.registers.l,
            Reg8::HlIndirect => {
                let address = self.registers.get_hl();
                self.bus.read_byte(address)
            }
            Reg8::A => self.registers.a,
        }
    }

    fn write_reg8(&mut self, reg: Reg8, value: u8) {
        match reg {
            Reg8::B => self.registers.b = value,
            Reg8::C => self.registers.c = value,
            Reg8::D => self.registers.d = value,
            Reg8::E => self.registers.e = value,
            Reg8::H => self.registers.h = value,
            Reg8::L => self.registers.l = value,
            Reg8::HlIndirect => {
                let address = self.registers.get_hl();
                self.bus.write_byte(address, value);
            }
            Reg8::A => self.registers.a = value,
        }
    }
}
