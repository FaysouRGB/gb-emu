#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Instruction {
    Add(Reg8),
    Jp(JumpTest),
    JpHl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum JumpTest {
    NotZero,
    Zero,
    NotCarry,
    Carry,
    Always,
}

impl JumpTest {
    fn from_bits(bits: u8) -> Self {
        match bits {
            0 => JumpTest::NotZero,
            1 => JumpTest::Zero,
            2 => JumpTest::NotCarry,
            3 => JumpTest::Carry,
            _ => panic!("Invalid bits for JumpTest: {}", bits),
        }
    }
}

impl Instruction {
    pub(super) fn from_byte(byte: u8, prefixed: bool) -> Option<Self> {
        if prefixed {
            Instruction::from_byte_prefixed(byte)
        } else {
            Instruction::from_byte_unprefixed(byte)
        }
    }

    fn from_byte_prefixed(byte: u8) -> Option<Instruction> {
        None
    }

    fn from_byte_unprefixed(byte: u8) -> Option<Instruction> {
        match byte {
            0x80..=0x87 => Some(Instruction::Add(Reg8::from_bits(byte & 0b111))),
            0xC3 => Some(Instruction::Jp(JumpTest::Always)),
            0xC2 | 0xCA | 0xD2 | 0xDA => {
                Some(Instruction::Jp(JumpTest::from_bits((byte >> 3) & 0b11)))
            }
            0xE9 => Some(Instruction::JpHl),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reg8 {
    B,
    C,
    D,
    E,
    H,
    L,
    HlIndirect,
    A,
}

impl Reg8 {
    fn from_bits(bits: u8) -> Reg8 {
        match bits {
            0 => Reg8::B,
            1 => Reg8::C,
            2 => Reg8::D,
            3 => Reg8::E,
            4 => Reg8::H,
            5 => Reg8::L,
            6 => Reg8::HlIndirect,
            7 => Reg8::A,
            _ => panic!("Invalid bits for Reg8: {}", bits),
        }
    }
}
