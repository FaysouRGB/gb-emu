#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Registers {
    pub(crate) a: u8,
    pub(crate) b: u8,
    pub(crate) c: u8,
    pub(crate) d: u8,
    pub(crate) e: u8,
    pub(crate) f: Flags,
    pub(crate) h: u8,
    pub(crate) l: u8,
}

impl Registers {
    pub(crate) fn af(&self) -> u16 {
        u16::from_be_bytes([self.a, self.f.into()])
    }

    pub(crate) fn set_af(&mut self, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.a = hi;
        self.f = lo.into();
    }

    pub(crate) fn bc(&self) -> u16 {
        u16::from_be_bytes([self.b, self.c])
    }

    pub(crate) fn set_bc(&mut self, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.b = hi;
        self.c = lo;
    }

    pub(crate) fn de(&self) -> u16 {
        u16::from_be_bytes([self.d, self.e])
    }

    pub(crate) fn set_de(&mut self, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.d = hi;
        self.e = lo;
    }

    pub(crate) fn hl(&self) -> u16 {
        u16::from_be_bytes([self.h, self.l])
    }

    pub(crate) fn set_hl(&mut self, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.h = hi;
        self.l = lo;
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Flags {
    pub(crate) z: bool,
    pub(crate) n: bool,
    pub(crate) h: bool,
    pub(crate) c: bool,
}

impl Flags {
    const Z_BIT: u8 = 7;
    const N_BIT: u8 = 6;
    const H_BIT: u8 = 5;
    const C_BIT: u8 = 4;
}

impl From<Flags> for u8 {
    fn from(flags: Flags) -> u8 {
        (u8::from(flags.z) << Flags::Z_BIT)
            | (u8::from(flags.n) << Flags::N_BIT)
            | (u8::from(flags.h) << Flags::H_BIT)
            | (u8::from(flags.c) << Flags::C_BIT)
    }
}

impl From<u8> for Flags {
    fn from(value: u8) -> Self {
        Self {
            z: (value & (1 << Flags::Z_BIT)) != 0,
            n: (value & (1 << Flags::N_BIT)) != 0,
            h: (value & (1 << Flags::H_BIT)) != 0,
            c: (value & (1 << Flags::C_BIT)) != 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bc_round_trip() {
        let mut r = Registers::default();
        r.set_bc(0xBEEF);
        assert_eq!(r.b, 0xBE);
        assert_eq!(r.c, 0xEF);
        assert_eq!(r.bc(), 0xBEEF);
    }

    #[test]
    fn af_drops_low_nibble_of_f() {
        let mut r = Registers::default();
        r.set_af(0x12FF);
        assert_eq!(r.af(), 0x12F0);
    }
}
