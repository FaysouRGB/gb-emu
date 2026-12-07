use super::Cpu;
use super::alu;
use super::instruction::{AluOp, Condition, Indirect, Instruction, R8, R16, R16Stack, ShiftOp};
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
                if !self.ime && bus.pending_interrupts() != 0 {
                    self.halt_bug = true;
                } else {
                    self.halted = true;
                }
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
            Instruction::LdR16Imm(r) => {
                let value = self.fetch_u16(bus);
                self.write_r16(r, value);
                12
            }
            Instruction::Push(r) => {
                let value = match r {
                    R16Stack::AF => self.registers.af(),
                    R16Stack::BC => self.registers.bc(),
                    R16Stack::DE => self.registers.de(),
                    R16Stack::HL => self.registers.hl(),
                };
                self.push_u16(value, bus);
                16
            }
            Instruction::Pop(r) => {
                let value = self.pop_u16(bus);
                match r {
                    R16Stack::AF => self.registers.set_af(value),
                    R16Stack::BC => self.registers.set_bc(value),
                    R16Stack::DE => self.registers.set_de(value),
                    R16Stack::HL => self.registers.set_hl(value),
                }
                12
            }
            Instruction::Call(condition) => {
                let address = self.fetch_u16(bus);
                if self.condition_met(condition) {
                    self.push_u16(self.pc, bus);
                    self.pc = address;
                    24
                } else {
                    12
                }
            }
            Instruction::Ret(condition) => {
                if condition == Condition::Always {
                    self.pc = self.pop_u16(bus);
                    16
                } else if self.condition_met(condition) {
                    self.pc = self.pop_u16(bus);
                    20
                } else {
                    8
                }
            }
            Instruction::Nop => 4,
            Instruction::Stop => {
                self.fetch_u8(bus);
                4
            }
            Instruction::Di => {
                self.ime = false;
                4
            }
            Instruction::Ei => {
                self.ei_delay = true;
                4
            }
            Instruction::LdIndA(ind) => {
                let (address, cycles) = self.indirect_address(ind, bus);
                bus.write(address, self.registers.a);
                cycles
            }
            Instruction::LdAInd(ind) => {
                let (address, cycles) = self.indirect_address(ind, bus);
                self.registers.a = bus.read(address);
                cycles
            }
            Instruction::IncR16(r) => {
                let v = self.read_r16(r);
                self.write_r16(r, v.wrapping_add(1));
                8
            }
            Instruction::DecR16(r) => {
                let v = self.read_r16(r);
                self.write_r16(r, v.wrapping_sub(1));
                8
            }
            Instruction::Shift(op, r) => {
                let v = self.read_r8(r, bus);
                let f = &mut self.registers.f;
                let result = match op {
                    ShiftOp::Rlc => alu::rlc(v, f),
                    ShiftOp::Rrc => alu::rrc(v, f),
                    ShiftOp::Rl => alu::rl(v, f),
                    ShiftOp::Rr => alu::rr(v, f),
                    ShiftOp::Sla => alu::sla(v, f),
                    ShiftOp::Sra => alu::sra(v, f),
                    ShiftOp::Swap => alu::swap(v, f),
                    ShiftOp::Srl => alu::srl(v, f),
                };
                self.write_r8(r, result, bus);
                if r == R8::HlIndirect { 16 } else { 8 }
            }
            Instruction::Bit(n, r) => {
                let v = self.read_r8(r, bus);
                let f = &mut self.registers.f;
                f.z = v & (1 << n) == 0;
                f.n = false;
                f.h = true;
                if r == R8::HlIndirect { 12 } else { 8 }
            }
            Instruction::Res(n, r) => {
                let v = self.read_r8(r, bus);
                self.write_r8(r, v & !(1 << n), bus);
                if r == R8::HlIndirect { 16 } else { 8 }
            }
            Instruction::Set(n, r) => {
                let v = self.read_r8(r, bus);
                self.write_r8(r, v | (1 << n), bus);
                if r == R8::HlIndirect { 16 } else { 8 }
            }
            Instruction::RotateA(op) => {
                let a = self.registers.a;
                let f = &mut self.registers.f;
                self.registers.a = match op {
                    ShiftOp::Rlc => alu::rlc(a, f),
                    ShiftOp::Rrc => alu::rrc(a, f),
                    ShiftOp::Rl => alu::rl(a, f),
                    ShiftOp::Rr => alu::rr(a, f),
                    _ => unreachable!(),
                };
                self.registers.f.z = false;
                4
            }
            Instruction::AddHl(r) => {
                let hl = self.registers.hl();
                let v = self.read_r16(r);
                let (result, carry) = hl.overflowing_add(v);
                let f = &mut self.registers.f;
                f.n = false;
                f.h = (hl & 0x0FFF) + (v & 0x0FFF) > 0x0FFF;
                f.c = carry;
                self.registers.set_hl(result);
                8
            }
            Instruction::Rst(target) => {
                self.push_u16(self.pc, bus);
                self.pc = target as u16;
                16
            }
            Instruction::Reti => {
                self.pc = self.pop_u16(bus);
                self.ime = true;
                16
            }
            Instruction::LdImmSp => {
                let address = self.fetch_u16(bus);
                let [lo, hi] = self.sp.to_le_bytes();
                bus.write(address, lo);
                bus.write(address.wrapping_add(1), hi);
                20
            }
            Instruction::LdSpHl => {
                self.sp = self.registers.hl();
                8
            }
            Instruction::AddSpE => {
                self.sp = self.sp_plus_e(bus);
                16
            }
            Instruction::LdHlSpE => {
                let v = self.sp_plus_e(bus);
                self.registers.set_hl(v);
                12
            }
            Instruction::Cpl => {
                self.registers.a = !self.registers.a;
                self.registers.f.n = true;
                self.registers.f.h = true;
                4
            }
            Instruction::Scf => {
                let f = &mut self.registers.f;
                f.n = false;
                f.h = false;
                f.c = true;
                4
            }
            Instruction::Ccf => {
                let f = &mut self.registers.f;
                f.n = false;
                f.h = false;
                f.c = !f.c;
                4
            }
            Instruction::Daa => {
                self.daa();
                4
            }
        }
    }

    pub(super) fn service_interrupt(&mut self, pending: u8, bus: &mut Bus) -> u8 {
        let bit = pending.trailing_zeros() as u8;
        bus.clear_interrupt(bit);
        self.ime = false;
        self.push_u16(self.pc, bus);
        self.pc = 0x0040 + 8 * bit as u16;
        20
    }

    fn sp_plus_e(&mut self, bus: &Bus) -> u16 {
        let e = self.fetch_u8(bus);
        let sp = self.sp;
        let f = &mut self.registers.f;
        f.z = false;
        f.n = false;
        f.h = (sp & 0x0F) + (e as u16 & 0x0F) > 0x0F;
        f.c = (sp & 0xFF) + (e as u16) > 0xFF;
        sp.wrapping_add_signed(e as i8 as i16)
    }

    fn daa(&mut self) {
        let mut a = self.registers.a;
        let f = &mut self.registers.f;
        let mut adjust = 0u8;
        let mut carry = f.c;
        if f.n {
            if f.h {
                adjust |= 0x06;
            }
            if f.c {
                adjust |= 0x60;
            }
            a = a.wrapping_sub(adjust);
        } else {
            if f.h || a & 0x0F > 0x09 {
                adjust |= 0x06;
            }
            if f.c || a > 0x99 {
                adjust |= 0x60;
                carry = true;
            }
            a = a.wrapping_add(adjust);
        }
        f.z = a == 0;
        f.h = false;
        f.c = carry;
        self.registers.a = a;
    }

    fn indirect_address(&mut self, ind: Indirect, bus: &Bus) -> (u16, u8) {
        match ind {
            Indirect::BC => (self.registers.bc(), 8),
            Indirect::DE => (self.registers.de(), 8),
            Indirect::HlInc => {
                let hl = self.registers.hl();
                self.registers.set_hl(hl.wrapping_add(1));
                (hl, 8)
            }
            Indirect::HlDec => {
                let hl = self.registers.hl();
                self.registers.set_hl(hl.wrapping_sub(1));
                (hl, 8)
            }
            Indirect::HighC => (0xFF00 | self.registers.c as u16, 8),
            Indirect::HighImm => (0xFF00 | self.fetch_u8(bus) as u16, 12),
            Indirect::Imm => (self.fetch_u16(bus), 16),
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

    fn read_r16(&self, r: R16) -> u16 {
        match r {
            R16::BC => self.registers.bc(),
            R16::DE => self.registers.de(),
            R16::HL => self.registers.hl(),
            R16::SP => self.sp,
        }
    }

    fn write_r16(&mut self, r: R16, value: u16) {
        match r {
            R16::BC => self.registers.set_bc(value),
            R16::DE => self.registers.set_de(value),
            R16::HL => self.registers.set_hl(value),
            R16::SP => self.sp = value,
        }
    }

    fn push_u16(&mut self, value: u16, bus: &mut Bus) {
        let [hi, lo] = value.to_be_bytes();
        self.sp = self.sp.wrapping_sub(1);
        bus.write(self.sp, hi);
        self.sp = self.sp.wrapping_sub(1);
        bus.write(self.sp, lo);
    }

    fn pop_u16(&mut self, bus: &Bus) -> u16 {
        let lo = bus.read(self.sp);
        self.sp = self.sp.wrapping_add(1);
        let hi = bus.read(self.sp);
        self.sp = self.sp.wrapping_add(1);
        u16::from_le_bytes([lo, hi])
    }
}
