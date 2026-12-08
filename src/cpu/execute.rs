use super::Cpu;
use super::alu;
use super::instruction::{AluOp, Condition, Indirect, Instruction, R8, R16, R16Stack, ShiftOp};
use crate::bus::Bus;

impl Cpu {
    pub(super) fn execute(&mut self, instruction: Instruction, bus: &mut Bus) {
        match instruction {
            Instruction::Nop => {}
            Instruction::Stop => {
                self.fetch_u8(bus);
            }
            Instruction::Halt => {
                if !self.ime && bus.pending_interrupts() != 0 {
                    self.halt_bug = true;
                } else {
                    self.halted = true;
                }
            }
            Instruction::Di => {
                self.ime = false;
            }
            Instruction::Ei => {
                self.ei_delay = true;
            }
            Instruction::Daa => {
                self.daa();
            }
            Instruction::Cpl => {
                self.registers.a = !self.registers.a;
                self.registers.f.n = true;
                self.registers.f.h = true;
            }
            Instruction::Scf => {
                let f = &mut self.registers.f;
                f.n = false;
                f.h = false;
                f.c = true;
            }
            Instruction::Ccf => {
                let f = &mut self.registers.f;
                f.n = false;
                f.h = false;
                f.c = !f.c;
            }
            Instruction::Ld(dst, src) => {
                let value = self.read_r8(src, bus);
                self.write_r8(dst, value, bus);
            }
            Instruction::LdImm(dst) => {
                let n = self.fetch_u8(bus);
                self.write_r8(dst, n, bus);
            }
            Instruction::LdR16Imm(r) => {
                let value = self.fetch_u16(bus);
                self.write_r16(r, value);
            }
            Instruction::LdIndA(ind) => {
                let address = self.indirect_address(ind, bus);
                self.write(bus, address, self.registers.a);
            }
            Instruction::LdAInd(ind) => {
                let address = self.indirect_address(ind, bus);
                self.registers.a = match ind {
                    Indirect::HlInc | Indirect::HlDec => self.read_inc(bus, address),
                    _ => self.read(bus, address),
                };
            }
            Instruction::LdImmSp => {
                let address = self.fetch_u16(bus);
                let [lo, hi] = self.sp.to_le_bytes();
                self.write(bus, address, lo);
                self.write(bus, address.wrapping_add(1), hi);
            }
            Instruction::LdSpHl => {
                self.sp = self.registers.hl();
                self.tick(bus); // internal: copy HL into SP
            }
            Instruction::LdHlSpE => {
                let v = self.sp_plus_e(bus);
                self.registers.set_hl(v);
                self.tick(bus); // internal: 16-bit add
            }
            Instruction::Alu(op, operand) => {
                let value = self.read_r8(operand, bus);
                self.alu(op, value);
            }
            Instruction::AluImm(op) => {
                let n = self.fetch_u8(bus);
                self.alu(op, n);
            }
            Instruction::Inc(r) => {
                let value = self.read_r8(r, bus);
                let result = alu::inc(value, &mut self.registers.f);
                self.write_r8(r, result, bus);
            }
            Instruction::Dec(r) => {
                let value = self.read_r8(r, bus);
                let result = alu::dec(value, &mut self.registers.f);
                self.write_r8(r, result, bus);
            }
            Instruction::IncR16(r) => {
                let v = self.read_r16(r);
                self.write_r16(r, v.wrapping_add(1));
                self.tick_inc(bus, v); // internal: 16-bit increment
            }
            Instruction::DecR16(r) => {
                let v = self.read_r16(r);
                self.write_r16(r, v.wrapping_sub(1));
                self.tick_inc(bus, v); // internal: 16-bit decrement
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
                self.tick(bus); // internal: 16-bit add takes a second ALU pass
            }
            Instruction::AddSpE => {
                self.sp = self.sp_plus_e(bus);
                self.tick(bus); // internal: low byte add
                self.tick(bus); // internal: high byte add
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
            }
            Instruction::Bit(n, r) => {
                let v = self.read_r8(r, bus);
                let f = &mut self.registers.f;
                f.z = v & (1 << n) == 0;
                f.n = false;
                f.h = true;
            }
            Instruction::Res(n, r) => {
                let v = self.read_r8(r, bus);
                self.write_r8(r, v & !(1 << n), bus);
            }
            Instruction::Set(n, r) => {
                let v = self.read_r8(r, bus);
                self.write_r8(r, v | (1 << n), bus);
            }
            Instruction::Jp(condition) => {
                let address = self.fetch_u16(bus);
                if self.condition_met(condition) {
                    self.pc = address;
                    self.tick(bus); // internal: load PC
                }
            }
            Instruction::JpHl => {
                self.pc = self.registers.hl();
            }
            Instruction::Jr(condition) => {
                let offset = self.fetch_u8(bus) as i8;
                if self.condition_met(condition) {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                    self.tick(bus); // internal: add offset to PC
                }
            }
            Instruction::Call(condition) => {
                let address = self.fetch_u16(bus);
                if self.condition_met(condition) {
                    self.tick_inc(bus, self.sp); // internal: decrement SP
                    self.push_u16(self.pc, bus);
                    self.pc = address;
                }
            }
            Instruction::Ret(condition) => {
                if condition != Condition::Always {
                    self.tick(bus); // internal: check the condition
                }
                if self.condition_met(condition) {
                    self.pc = self.pop_u16(bus);
                    self.tick(bus); // internal: load PC
                }
            }
            Instruction::Reti => {
                self.pc = self.pop_u16(bus);
                self.tick(bus); // internal: load PC
                self.ime = true;
            }
            Instruction::Rst(target) => {
                self.tick_inc(bus, self.sp); // internal: decrement SP
                self.push_u16(self.pc, bus);
                self.pc = target as u16;
            }
            Instruction::Push(r) => {
                let value = match r {
                    R16Stack::BC => self.registers.bc(),
                    R16Stack::DE => self.registers.de(),
                    R16Stack::HL => self.registers.hl(),
                    R16Stack::AF => self.registers.af(),
                };
                self.tick_inc(bus, self.sp); // internal: decrement SP
                self.push_u16(value, bus);
            }
            Instruction::Pop(r) => {
                let value = self.pop_u16(bus);
                match r {
                    R16Stack::BC => self.registers.set_bc(value),
                    R16Stack::DE => self.registers.set_de(value),
                    R16Stack::HL => self.registers.set_hl(value),
                    R16Stack::AF => self.registers.set_af(value),
                }
            }
        }
    }

    pub(super) fn service_interrupt(&mut self, pending: u8, bus: &mut Bus) {
        let bit = pending.trailing_zeros() as u8;
        bus.clear_interrupt(bit);
        self.ime = false;
        self.tick(bus); // internal
        self.tick_inc(bus, self.sp); // internal: decrement SP
        self.push_u16(self.pc, bus);
        self.pc = 0x0040 + 8 * bit as u16;
        self.tick(bus); // internal: load PC
    }

    fn sp_plus_e(&mut self, bus: &mut Bus) -> u16 {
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

    fn indirect_address(&mut self, ind: Indirect, bus: &mut Bus) -> u16 {
        match ind {
            Indirect::BC => self.registers.bc(),
            Indirect::DE => self.registers.de(),
            Indirect::HlInc => {
                let hl = self.registers.hl();
                self.registers.set_hl(hl.wrapping_add(1));
                hl
            }
            Indirect::HlDec => {
                let hl = self.registers.hl();
                self.registers.set_hl(hl.wrapping_sub(1));
                hl
            }
            Indirect::HighC => 0xFF00 | self.registers.c as u16,
            Indirect::HighImm => 0xFF00 | self.fetch_u8(bus) as u16,
            Indirect::Imm => self.fetch_u16(bus),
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

    fn read_r8(&mut self, operand: R8, bus: &mut Bus) -> u8 {
        match operand {
            R8::B => self.registers.b,
            R8::C => self.registers.c,
            R8::D => self.registers.d,
            R8::E => self.registers.e,
            R8::H => self.registers.h,
            R8::L => self.registers.l,
            R8::HlIndirect => self.read(bus, self.registers.hl()),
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
            R8::HlIndirect => self.write(bus, self.registers.hl(), value),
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
        self.write(bus, self.sp, hi);
        self.sp = self.sp.wrapping_sub(1);
        self.write(bus, self.sp, lo);
    }

    fn pop_u16(&mut self, bus: &mut Bus) -> u16 {
        let lo = self.read_inc(bus, self.sp);
        self.sp = self.sp.wrapping_add(1);
        let hi = self.read_inc(bus, self.sp);
        self.sp = self.sp.wrapping_add(1);
        u16::from_le_bytes([lo, hi])
    }
}
