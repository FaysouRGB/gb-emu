#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShiftOp {
    Rlc,
    Rrc,
    Rl,
    Rr,
    Sla,
    Sra,
    Swap,
    Srl,
}

impl ShiftOp {
    fn from_bits(bits: u8) -> Self {
        match bits & 0b111 {
            0 => ShiftOp::Rlc,
            1 => ShiftOp::Rrc,
            2 => ShiftOp::Rl,
            3 => ShiftOp::Rr,
            4 => ShiftOp::Sla,
            5 => ShiftOp::Sra,
            6 => ShiftOp::Swap,
            _ => ShiftOp::Srl,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Indirect {
    BC,
    DE,
    HlInc,
    HlDec,
    HighC,
    HighImm,
    Imm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Instruction {
    Ld(R8, R8),
    LdImm(R8),
    Halt,
    Alu(AluOp, R8),
    AluImm(AluOp),
    Jp(Condition),
    Jr(Condition),
    JpHl,
    Inc(R8),
    Dec(R8),
    LdR16Imm(R16),
    Push(R16Stack),
    Pop(R16Stack),
    Call(Condition),
    Ret(Condition),
    Nop,
    Stop,
    Di,
    Ei,
    LdIndA(Indirect),
    LdAInd(Indirect),
    IncR16(R16),
    DecR16(R16),
    Shift(ShiftOp, R8),
    Bit(u8, R8),
    Res(u8, R8),
    Set(u8, R8),
    RotateA(ShiftOp),
    AddHl(R16),
    Rst(u8),
    Reti,
    LdImmSp,
    LdSpHl,
    AddSpE,
    LdHlSpE,
    Daa,
    Cpl,
    Scf,
    Ccf,
}

impl Instruction {
    pub(crate) fn decode(opcode: u8) -> Option<Self> {
        match opcode {
            0x00 => Some(Instruction::Nop),
            0x10 => Some(Instruction::Stop),
            0xF3 => Some(Instruction::Di),
            0xFB => Some(Instruction::Ei),
            0x02 => Some(Instruction::LdIndA(Indirect::BC)),
            0x12 => Some(Instruction::LdIndA(Indirect::DE)),
            0x22 => Some(Instruction::LdIndA(Indirect::HlInc)),
            0x32 => Some(Instruction::LdIndA(Indirect::HlDec)),
            0x0A => Some(Instruction::LdAInd(Indirect::BC)),
            0x1A => Some(Instruction::LdAInd(Indirect::DE)),
            0x2A => Some(Instruction::LdAInd(Indirect::HlInc)),
            0x3A => Some(Instruction::LdAInd(Indirect::HlDec)),
            0xE0 => Some(Instruction::LdIndA(Indirect::HighImm)),
            0xF0 => Some(Instruction::LdAInd(Indirect::HighImm)),
            0xE2 => Some(Instruction::LdIndA(Indirect::HighC)),
            0xF2 => Some(Instruction::LdAInd(Indirect::HighC)),
            0xEA => Some(Instruction::LdIndA(Indirect::Imm)),
            0xFA => Some(Instruction::LdAInd(Indirect::Imm)),
            0xCD => Some(Instruction::Call(Condition::Always)),
            0x07 => Some(Instruction::RotateA(ShiftOp::Rlc)),
            0x0F => Some(Instruction::RotateA(ShiftOp::Rrc)),
            0x17 => Some(Instruction::RotateA(ShiftOp::Rl)),
            0x1F => Some(Instruction::RotateA(ShiftOp::Rr)),
            0x08 => Some(Instruction::LdImmSp),
            0xF9 => Some(Instruction::LdSpHl),
            0xE8 => Some(Instruction::AddSpE),
            0xF8 => Some(Instruction::LdHlSpE),
            0xD9 => Some(Instruction::Reti),
            0x27 => Some(Instruction::Daa),
            0x2F => Some(Instruction::Cpl),
            0x37 => Some(Instruction::Scf),
            0x3F => Some(Instruction::Ccf),
            0xC4 | 0xCC | 0xD4 | 0xDC => Some(Instruction::Call(Condition::from_bits(opcode >> 3))),
            0xC9 => Some(Instruction::Ret(Condition::Always)),
            0xC0 | 0xC8 | 0xD0 | 0xD8 => Some(Instruction::Ret(Condition::from_bits(opcode >> 3))),
            0x18 => Some(Instruction::Jr(Condition::Always)),
            0x20 | 0x28 | 0x30 | 0x38 => Some(Instruction::Jr(Condition::from_bits(opcode >> 3))),
            0x76 => Some(Instruction::Halt),
            0x40..=0x7F => Some(Instruction::Ld(
                R8::from_bits(opcode >> 3),
                R8::from_bits(opcode),
            )),
            0x80..=0xBF => Some(Instruction::Alu(
                AluOp::from_bits(opcode >> 3),
                R8::from_bits(opcode),
            )),
            0xC3 => Some(Instruction::Jp(Condition::Always)),
            0xC2 | 0xCA | 0xD2 | 0xDA => Some(Instruction::Jp(Condition::from_bits(opcode >> 3))),
            0xE9 => Some(Instruction::JpHl),
            _ if opcode & 0b1100_0111 == 0b0000_0110 => {
                Some(Instruction::LdImm(R8::from_bits(opcode >> 3)))
            }
            _ if opcode & 0b1100_0111 == 0b1100_0110 => {
                Some(Instruction::AluImm(AluOp::from_bits(opcode >> 3)))
            }
            _ if opcode & 0b1100_0111 == 0b0000_0100 => {
                Some(Instruction::Inc(R8::from_bits(opcode >> 3)))
            }
            _ if opcode & 0b1100_0111 == 0b0000_0101 => {
                Some(Instruction::Dec(R8::from_bits(opcode >> 3)))
            }
            _ if opcode & 0b1100_1111 == 0b0000_0001 => {
                Some(Instruction::LdR16Imm(R16::from_bits(opcode >> 4)))
            }
            _ if opcode & 0b1100_1111 == 0b1100_0001 => {
                Some(Instruction::Pop(R16Stack::from_bits(opcode >> 4)))
            }
            _ if opcode & 0b1100_1111 == 0b1100_0101 => {
                Some(Instruction::Push(R16Stack::from_bits(opcode >> 4)))
            }
            _ if opcode & 0b1100_1111 == 0b0000_0011 => {
                Some(Instruction::IncR16(R16::from_bits(opcode >> 4)))
            }
            _ if opcode & 0b1100_1111 == 0b0000_1011 => {
                Some(Instruction::DecR16(R16::from_bits(opcode >> 4)))
            }
            _ if opcode & 0b1100_1111 == 0b0000_1001 => {
                Some(Instruction::AddHl(R16::from_bits(opcode >> 4)))
            }
            _ if opcode & 0b1100_0111 == 0b1100_0111 => {
                Some(Instruction::Rst(opcode & 0b0011_1000))
            }
            _ => None,
        }
    }

    pub(crate) fn decode_cb(opcode: u8) -> Option<Self> {
        let r = R8::from_bits(opcode);
        let n = (opcode >> 3) & 0b111;
        Some(match opcode >> 6 {
            0 => Instruction::Shift(ShiftOp::from_bits(n), r),
            1 => Instruction::Bit(n, r),
            2 => Instruction::Res(n, r),
            _ => Instruction::Set(n, r),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AluOp {
    Add,
    Adc,
    Sub,
    Sbc,
    And,
    Xor,
    Or,
    Cp,
}

impl AluOp {
    fn from_bits(bits: u8) -> Self {
        match bits & 0b111 {
            0 => AluOp::Add,
            1 => AluOp::Adc,
            2 => AluOp::Sub,
            3 => AluOp::Sbc,
            4 => AluOp::And,
            5 => AluOp::Xor,
            6 => AluOp::Or,
            _ => AluOp::Cp,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum R8 {
    B,
    C,
    D,
    E,
    H,
    L,
    HlIndirect,
    A,
}

impl R8 {
    fn from_bits(bits: u8) -> Self {
        match bits & 0b111 {
            0 => R8::B,
            1 => R8::C,
            2 => R8::D,
            3 => R8::E,
            4 => R8::H,
            5 => R8::L,
            6 => R8::HlIndirect,
            _ => R8::A,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum R16 {
    BC,
    DE,
    HL,
    SP,
}

impl R16 {
    fn from_bits(bits: u8) -> Self {
        match bits & 0b11 {
            0 => R16::BC,
            1 => R16::DE,
            2 => R16::HL,
            _ => R16::SP,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum R16Stack {
    BC,
    DE,
    HL,
    AF,
}

impl R16Stack {
    fn from_bits(bits: u8) -> Self {
        match bits & 0b11 {
            0 => R16Stack::BC,
            1 => R16Stack::DE,
            2 => R16Stack::HL,
            _ => R16Stack::AF,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Condition {
    NotZero,
    Zero,
    NotCarry,
    Carry,
    Always,
}

impl Condition {
    fn from_bits(bits: u8) -> Self {
        match bits & 0b11 {
            0 => Condition::NotZero,
            1 => Condition::Zero,
            2 => Condition::NotCarry,
            _ => Condition::Carry,
        }
    }
}
