mod alu;
mod execute;
mod instruction;
mod registers;

use crate::Error;
use crate::bus::Bus;
use crate::ppu::OamBug;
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
    cycles: u8,
}

impl Cpu {
    pub(crate) fn step(&mut self, bus: &mut Bus) -> Result<u8, Error> {
        self.cycles = 0;
        let pending = bus.pending_interrupts();
        let mut woke_up = false;
        if self.halted {
            if pending == 0 {
                self.tick(bus);
                return Ok(self.cycles);
            }
            self.halted = false;
            woke_up = true;
        }

        if self.ime && pending != 0 {
            if woke_up {
                self.tick(bus);
            }
            if std::mem::take(&mut self.halt_bug) {
                self.pc = self.pc.wrapping_sub(1); // return to HALT, not past it
            }
            self.service_interrupt(pending, bus);
            return Ok(self.cycles);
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
            Instruction::decode(opcode).ok_or(Error::UnknownInstruction {
                opcode,
                address: opcode_address,
            })?
        };

        self.execute(instruction, bus);
        if ei_was_pending && instruction != Instruction::Di {
            self.ime = true;
        }
        Ok(self.cycles)
    }

    fn tick(&mut self, bus: &mut Bus) {
        bus.tick(4);
        self.cycles += 4;
    }

    fn tick_inc(&mut self, bus: &mut Bus, address: u16) {
        self.tick(bus);
        bus.oam_bug(address, OamBug::Write);
    }

    fn read(&mut self, bus: &mut Bus, address: u16) -> u8 {
        self.tick(bus);
        bus.oam_bug(address, OamBug::Read);
        bus.read(address)
    }

    fn read_inc(&mut self, bus: &mut Bus, address: u16) -> u8 {
        self.tick(bus);
        bus.oam_bug(address, OamBug::ReadInc);
        bus.read(address)
    }

    fn write(&mut self, bus: &mut Bus, address: u16, value: u8) {
        self.tick(bus);
        bus.oam_bug(address, OamBug::Write);
        bus.write(address, value);
    }

    fn fetch_u8(&mut self, bus: &mut Bus) -> u8 {
        let byte = self.read(bus, self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }

    fn fetch_u16(&mut self, bus: &mut Bus) -> u16 {
        let lo = self.fetch_u8(bus);
        let hi = self.fetch_u8(bus);
        u16::from_le_bytes([lo, hi])
    }
}
