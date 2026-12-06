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

#[cfg(test)]
mod tests {
    use super::*;

    fn run(program: &[u8], steps: usize) -> (Cpu, Bus) {
        let mut bus = Bus::default();
        bus.load_rom(program);
        let mut cpu = Cpu::default();
        for _ in 0..steps {
            cpu.step(&mut bus);
        }
        (cpu, bus)
    }

    fn run_one(program: &[u8], setup: impl FnOnce(&mut Cpu)) -> (Cpu, Bus, u8) {
        let mut bus = Bus::default();
        bus.load_rom(program);
        let mut cpu = Cpu::default();
        setup(&mut cpu);
        let cycles = cpu.step(&mut bus);
        (cpu, bus, cycles)
    }

    #[test]
    fn add_a_b() {
        let (cpu, _, cycles) = run_one(&[0x80], |cpu| {
            cpu.registers.a = 0x0F;
            cpu.registers.b = 0x01;
        });
        assert_eq!(cpu.registers.a, 0x10);
        assert!(cpu.registers.f.h);
        assert!(!cpu.registers.f.z);
        assert_eq!(cpu.pc, 1);
        assert_eq!(cycles, 4);
    }

    #[test]
    fn xor_a_clears_a_and_sets_zero() {
        let (cpu, _, _) = run_one(&[0xAF], |cpu| cpu.registers.a = 0x42);
        assert_eq!(cpu.registers.a, 0);
        assert!(cpu.registers.f.z);
    }

    #[test]
    fn cp_sets_flags_without_changing_a() {
        let (cpu, _, _) = run_one(&[0xB8], |cpu| {
            cpu.registers.a = 0x05;
            cpu.registers.b = 0x05;
        });
        assert_eq!(cpu.registers.a, 0x05);
        assert!(cpu.registers.f.z);
        assert!(cpu.registers.f.n);
    }

    #[test]
    fn alu_reads_memory_at_hl() {
        let (cpu, _, cycles) = run_one(&[0x86, 0x22], |cpu| {
            cpu.registers.a = 0x10;
            cpu.registers.set_hl(0x0001);
        });
        assert_eq!(cpu.registers.a, 0x32);
        assert_eq!(cycles, 8);
    }

    #[test]
    fn jp_always() {
        let (cpu, _, cycles) = run_one(&[0xC3, 0x34, 0x12], |_| {});
        assert_eq!(cpu.pc, 0x1234);
        assert_eq!(cycles, 16);
    }

    #[test]
    fn jp_nz_not_taken_skips_operand() {
        let (cpu, _, cycles) = run_one(&[0xC2, 0x34, 0x12], |cpu| cpu.registers.f.z = true);
        assert_eq!(cpu.pc, 3);
        assert_eq!(cycles, 12);
    }

    #[test]
    fn jp_hl() {
        let (cpu, _, _) = run_one(&[0xE9], |cpu| cpu.registers.set_hl(0xC000));
        assert_eq!(cpu.pc, 0xC000);
    }

    #[test]
    #[should_panic(expected = "Unknown instruction 0xD3")]
    fn unknown_opcode_panics() {
        run_one(&[0xD3], |_| {});
    }

    #[test]
    fn ld_b_c() {
        let (cpu, _, cycles) = run_one(&[0x41], |cpu| cpu.registers.c = 0x99);
        assert_eq!(cpu.registers.b, 0x99);
        assert_eq!(cycles, 4);
    }

    #[test]
    fn ld_hl_indirect_a_writes_memory() {
        let (_, bus, cycles) = run_one(&[0x77], |cpu| {
            cpu.registers.a = 0x42;
            cpu.registers.set_hl(0xC000);
        });
        assert_eq!(bus.read(0xC000), 0x42);
        assert_eq!(cycles, 8);
    }

    #[test]
    fn opcode_0x76_is_halt_not_ld() {
        let (cpu, _, _) = run_one(&[0x76], |_| {});
        assert!(cpu.halted);
    }

    #[test]
    fn ld_b_imm() {
        let (cpu, _, cycles) = run_one(&[0x06, 0x42], |_| {});
        assert_eq!(cpu.registers.b, 0x42);
        assert_eq!(cpu.pc, 2);
        assert_eq!(cycles, 8);
    }

    #[test]
    fn ld_hl_indirect_imm() {
        let (_, bus, cycles) = run_one(&[0x36, 0x99], |cpu| cpu.registers.set_hl(0xC000));
        assert_eq!(bus.read(0xC000), 0x99);
        assert_eq!(cycles, 12);
    }

    #[test]
    fn add_a_imm() {
        let (cpu, _, cycles) = run_one(&[0xC6, 0x05], |cpu| cpu.registers.a = 0x03);
        assert_eq!(cpu.registers.a, 0x08);
        assert_eq!(cpu.pc, 2);
        assert_eq!(cycles, 8);
    }

    #[test]
    fn cp_imm_leaves_a() {
        let (cpu, _, _) = run_one(&[0xFE, 0x10], |cpu| cpu.registers.a = 0x10);
        assert_eq!(cpu.registers.a, 0x10);
        assert!(cpu.registers.f.z);
    }

    #[test]
    fn small_program() {
        let (cpu, _) = run(
            &[
                0x3E, 0x05, // LD A, 5
                0x06, 0x03, // LD B, 3
                0x80, // ADD A, B
                0xFE, 0x08, // CP 8
            ],
            4,
        );
        assert_eq!(cpu.registers.a, 8);
        assert!(cpu.registers.f.z); // A == 8
        assert_eq!(cpu.pc, 7);
    }

    #[test]
    fn jr_forward() {
        let (cpu, _, cycles) = run_one(&[0x18, 0x05], |_| {});
        assert_eq!(cpu.pc, 2 + 5);
        assert_eq!(cycles, 12);
    }

    #[test]
    fn jr_backward_to_itself() {
        let (cpu, _, _) = run_one(&[0x18, 0xFE], |_| {});
        assert_eq!(cpu.pc, 0);
    }

    #[test]
    fn jr_nz_not_taken() {
        let (cpu, _, cycles) = run_one(&[0x20, 0x05], |cpu| cpu.registers.f.z = true);
        assert_eq!(cpu.pc, 2);
        assert_eq!(cycles, 8);
    }

    #[test]
    fn inc_hl_indirect_writes_memory() {
        let mut bus = Bus::default();
        bus.load_rom(&[0x34]);
        bus.write(0xC000, 0x41);
        let mut cpu = Cpu::default();
        cpu.registers.set_hl(0xC000);
        let cycles = cpu.step(&mut bus);
        assert_eq!(bus.read(0xC000), 0x42);
        assert_eq!(cycles, 12);
    }

    #[test]
    fn countdown_loop() {
        let (cpu, _) = run(
            &[
                0x06, 0x03, // 0: LD B, 3
                0x05, // 2: DEC B
                0x20, 0xFD, // 3: JR NZ, -3
            ],
            1 + 3 * 2,
        );
        assert_eq!(cpu.registers.b, 0);
        assert!(cpu.registers.f.z);
        assert_eq!(cpu.pc, 5);
    }
}
