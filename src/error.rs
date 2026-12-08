use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    RomTooSmall(usize),
    UnsupportedCartridge(u8),
    UnknownInstruction { opcode: u8, address: u16 },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::RomTooSmall(size) => {
                write!(
                    f,
                    "This file is too small to be a Game Boy ROM ({size} bytes)."
                )
            }
            Error::UnsupportedCartridge(kind) => {
                write!(f, "Cartridge type 0x{kind:02X} is not supported.")
            }
            Error::UnknownInstruction { opcode, address } => write!(
                f,
                "The game ran an invalid instruction (0x{opcode:02X} at 0x{address:04X})."
            ),
        }
    }
}

impl std::error::Error for Error {}
