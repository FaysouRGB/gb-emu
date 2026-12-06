use super::Cpu;
use super::alu;
use super::instruction::{AluOp, Condition, Instruction, R8};
use crate::bus::Bus;

impl Cpu {
    pub(super) fn execute(&mut self, instruction: Instruction, bus: &mut Bus) -> u8 {
        match instruction {
            Instruction::Ld(dst, src) => {
                let value = self.read_r8(src, bus);
                self.write_r8(dst, value, bus);
                if dst == R8::HlIndirect || src == R8::HlIndirect {
                    8
                } else {
                    4
                }
            }
            Instruction::LdImm(dst) => {
                let n = self.fetch_u8(bus);
                self.write_r8(dst, n, bus);
                if dst == R8::HlIndirect { 12 } else { 8 }
            }
            Instruction::Halt => {
                self.halted = true;
                4
            }
            Instruction::Alu(op, operand) => {
                let value = self.read_r8(operand, bus);
                self.alu(op, value);
                if operand == R8::HlIndirect { 8 } else { 4 }
            }
            Instruction::AluImm(op) => {
                let n = self.fetch_u8(bus);
                self.alu(op, n);
                8
            }
            Instruction::Jp(condition) => {
                let address = self.fetch_u16(bus);
                if self.condition_met(condition) {
                    self.pc = address;
                    16
                } else {
                    12
                }
            }
            Instruction::Jr(condition) => {
                let offset = self.fetch_u8(bus) as i8;
                if self.condition_met(condition) {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                    12
                } else {
                    8
                }
            }
            Instruction::JpHl => {
                self.pc = self.registers.hl();
                4
            }
            Instruction::Inc(r) => {
                let value = self.read_r8(r, bus);
                let result = alu::inc(value, &mut self.registers.f);
                self.write_r8(r, result, bus);
                if r == R8::HlIndirect { 12 } else { 4 }
            }
            Instruction::Dec(r) => {
                let value = self.read_r8(r, bus);
                let result = alu::dec(value, &mut self.registers.f);
                self.write_r8(r, result, bus);
                if r == R8::HlIndirect { 12 } else { 4 }
            }
        }
    }

    fn alu(&mut self, op: AluOp, value: u8) {
        let a = self.registers.a;
        let flags = &mut self.registers.f;
        let result = match op {
            AluOp::Add => alu::add(a, value, flags),
            AluOp::Adc => alu::adc(a, value, flags),
            AluOp::Sub | AluOp::Cp => alu::sub(a, value, flags),
            AluOp::Sbc => alu::sbc(a, value, flags),
            AluOp::And => alu::and(a, value, flags),
            AluOp::Xor => alu::xor(a, value, flags),
            AluOp::Or => alu::or(a, value, flags),
        };

        if op != AluOp::Cp {
            self.registers.a = result;
        }
    }

    fn condition_met(&self, condition: Condition) -> bool {
        let f = self.registers.f;
        match condition {
            Condition::NotZero => !f.z,
            Condition::Zero => f.z,
            Condition::NotCarry => !f.c,
            Condition::Carry => f.c,
            Condition::Always => true,
        }
    }

    fn read_r8(&self, operand: R8, bus: &Bus) -> u8 {
        match operand {
            R8::B => self.registers.b,
            R8::C => self.registers.c,
            R8::D => self.registers.d,
            R8::E => self.registers.e,
            R8::H => self.registers.h,
            R8::L => self.registers.l,
            R8::HlIndirect => bus.read(self.registers.hl()),
            R8::A => self.registers.a,
        }
    }

    fn write_r8(&mut self, operand: R8, value: u8, bus: &mut Bus) {
        match operand {
            R8::B => self.registers.b = value,
            R8::C => self.registers.c = value,
            R8::D => self.registers.d = value,
            R8::E => self.registers.e = value,
            R8::H => self.registers.h = value,
            R8::L => self.registers.l = value,
            R8::HlIndirect => bus.write(self.registers.hl(), value),
            R8::A => self.registers.a = value,
        }
    }
}
