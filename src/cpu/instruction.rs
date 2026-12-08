#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Instruction {
    Nop,
    Stop,
    Halt,
    Di,
    Ei,
    Daa,
    Cpl,
    Scf,
    Ccf,
    Ld(R8, R8),
    LdImm(R8),
    LdR16Imm(R16),
    LdIndA(Indirect),
    LdAInd(Indirect),
    LdImmSp,
    LdSpHl,
    LdHlSpE,
    Alu(AluOp, R8),
    AluImm(AluOp),
    Inc(R8),
    Dec(R8),
    IncR16(R16),
    DecR16(R16),
    AddHl(R16),
    AddSpE,
    RotateA(ShiftOp),
    Shift(ShiftOp, R8),
    Bit(u8, R8),
    Res(u8, R8),
    Set(u8, R8),
    Jp(Condition),
    JpHl,
    Jr(Condition),
    Call(Condition),
    Ret(Condition),
    Reti,
    Rst(u8),
    Push(R16Stack),
    Pop(R16Stack),
}

impl Instruction {
    pub(crate) fn decode(opcode: u8) -> Option<Self> {
        let condition = Condition::from_bits(opcode >> 3);
        let instruction = match opcode {
            0x00 => Self::Nop,
            0x02 => Self::LdIndA(Indirect::BC),
            0x07 => Self::RotateA(ShiftOp::Rlc),
            0x08 => Self::LdImmSp,
            0x0A => Self::LdAInd(Indirect::BC),
            0x0F => Self::RotateA(ShiftOp::Rrc),
            0x10 => Self::Stop,
            0x12 => Self::LdIndA(Indirect::DE),
            0x17 => Self::RotateA(ShiftOp::Rl),
            0x18 => Self::Jr(Condition::Always),
            0x1A => Self::LdAInd(Indirect::DE),
            0x1F => Self::RotateA(ShiftOp::Rr),
            0x20 | 0x28 | 0x30 | 0x38 => Self::Jr(condition),
            0x22 => Self::LdIndA(Indirect::HlInc),
            0x27 => Self::Daa,
            0x2A => Self::LdAInd(Indirect::HlInc),
            0x2F => Self::Cpl,
            0x32 => Self::LdIndA(Indirect::HlDec),
            0x37 => Self::Scf,
            0x3A => Self::LdAInd(Indirect::HlDec),
            0x3F => Self::Ccf,
            0x76 => Self::Halt,
            0x40..=0x7F => Self::Ld(R8::from_bits(opcode >> 3), R8::from_bits(opcode)),
            0x80..=0xBF => Self::Alu(AluOp::from_bits(opcode >> 3), R8::from_bits(opcode)),
            0xC0 | 0xC8 | 0xD0 | 0xD8 => Self::Ret(condition),
            0xC2 | 0xCA | 0xD2 | 0xDA => Self::Jp(condition),
            0xC3 => Self::Jp(Condition::Always),
            0xC4 | 0xCC | 0xD4 | 0xDC => Self::Call(condition),
            0xC9 => Self::Ret(Condition::Always),
            0xCD => Self::Call(Condition::Always),
            0xD9 => Self::Reti,
            0xE0 => Self::LdIndA(Indirect::HighImm),
            0xE2 => Self::LdIndA(Indirect::HighC),
            0xE8 => Self::AddSpE,
            0xE9 => Self::JpHl,
            0xEA => Self::LdIndA(Indirect::Imm),
            0xF0 => Self::LdAInd(Indirect::HighImm),
            0xF2 => Self::LdAInd(Indirect::HighC),
            0xF3 => Self::Di,
            0xF8 => Self::LdHlSpE,
            0xF9 => Self::LdSpHl,
            0xFA => Self::LdAInd(Indirect::Imm),
            0xFB => Self::Ei,
            _ if opcode & 0b1100_1111 == 0b0000_0001 => Self::LdR16Imm(R16::from_bits(opcode >> 4)),
            _ if opcode & 0b1100_1111 == 0b0000_0011 => Self::IncR16(R16::from_bits(opcode >> 4)),
            _ if opcode & 0b1100_0111 == 0b0000_0100 => Self::Inc(R8::from_bits(opcode >> 3)),
            _ if opcode & 0b1100_0111 == 0b0000_0101 => Self::Dec(R8::from_bits(opcode >> 3)),
            _ if opcode & 0b1100_0111 == 0b0000_0110 => Self::LdImm(R8::from_bits(opcode >> 3)),
            _ if opcode & 0b1100_1111 == 0b0000_1001 => Self::AddHl(R16::from_bits(opcode >> 4)),
            _ if opcode & 0b1100_1111 == 0b0000_1011 => Self::DecR16(R16::from_bits(opcode >> 4)),
            _ if opcode & 0b1100_1111 == 0b1100_0001 => Self::Pop(R16Stack::from_bits(opcode >> 4)),
            _ if opcode & 0b1100_1111 == 0b1100_0101 => {
                Self::Push(R16Stack::from_bits(opcode >> 4))
            }
            _ if opcode & 0b1100_0111 == 0b1100_0110 => Self::AluImm(AluOp::from_bits(opcode >> 3)),
            _ if opcode & 0b1100_0111 == 0b1100_0111 => Self::Rst(opcode & 0b0011_1000),
            _ => return None,
        };
        Some(instruction)
    }

    pub(crate) fn decode_cb(opcode: u8) -> Self {
        let r = R8::from_bits(opcode);
        let n = (opcode >> 3) & 0b111;
        match opcode >> 6 {
            0 => Self::Shift(ShiftOp::from_bits(n), r),
            1 => Self::Bit(n, r),
            2 => Self::Res(n, r),
            _ => Self::Set(n, r),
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
            0 => Self::B,
            1 => Self::C,
            2 => Self::D,
            3 => Self::E,
            4 => Self::H,
            5 => Self::L,
            6 => Self::HlIndirect,
            _ => Self::A,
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
            0 => Self::BC,
            1 => Self::DE,
            2 => Self::HL,
            _ => Self::SP,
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
            0 => Self::BC,
            1 => Self::DE,
            2 => Self::HL,
            _ => Self::AF,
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
            0 => Self::NotZero,
            1 => Self::Zero,
            2 => Self::NotCarry,
            _ => Self::Carry,
        }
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
            0 => Self::Add,
            1 => Self::Adc,
            2 => Self::Sub,
            3 => Self::Sbc,
            4 => Self::And,
            5 => Self::Xor,
            6 => Self::Or,
            _ => Self::Cp,
        }
    }
}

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
            0 => Self::Rlc,
            1 => Self::Rrc,
            2 => Self::Rl,
            3 => Self::Rr,
            4 => Self::Sla,
            5 => Self::Sra,
            6 => Self::Swap,
            _ => Self::Srl,
        }
    }
}
