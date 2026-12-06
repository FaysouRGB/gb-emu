#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Registers {
    pub(super) a: u8,
    pub(super) b: u8,
    pub(super) c: u8,
    pub(super) d: u8,
    pub(super) e: u8,
    pub(super) f: FlagsRegister,
    pub(super) h: u8,
    pub(super) l: u8,
}

impl Registers {
    pub(super) fn get_af(&self) -> u16 {
        u16::from_be_bytes([self.a, self.f.into()])
    }

    pub(super) fn set_af(&mut self, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.a = hi;
        self.f = lo.into();
    }

    pub(super) fn get_bc(&self) -> u16 {
        u16::from_be_bytes([self.b, self.c])
    }

    pub(super) fn set_bc(&mut self, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.b = hi;
        self.c = lo;
    }

    pub(super) fn get_de(&self) -> u16 {
        u16::from_be_bytes([self.d, self.e])
    }

    pub(super) fn set_de(&mut self, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.d = hi;
        self.e = lo;
    }

    pub(super) fn get_hl(&self) -> u16 {
        u16::from_be_bytes([self.h, self.l])
    }

    pub(super) fn set_hl(&mut self, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.h = hi;
        self.l = lo;
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct FlagsRegister {
    pub(super) z: bool,
    pub(super) n: bool,
    pub(super) h: bool,
    pub(super) c: bool,
}

impl FlagsRegister {
    const Z_BIT: u8 = 7;
    const N_BIT: u8 = 6;
    const H_BIT: u8 = 5;
    const C_BIT: u8 = 4;
}

impl From<FlagsRegister> for u8 {
    fn from(flag: FlagsRegister) -> u8 {
        let mut value = 0u8;
        if flag.z {
            value |= 1 << FlagsRegister::Z_BIT;
        }
        if flag.n {
            value |= 1 << FlagsRegister::N_BIT;
        }
        if flag.h {
            value |= 1 << FlagsRegister::H_BIT;
        }
        if flag.c {
            value |= 1 << FlagsRegister::C_BIT;
        }
        value
    }
}

impl From<u8> for FlagsRegister {
    fn from(value: u8) -> Self {
        Self {
            z: (value & (1 << FlagsRegister::Z_BIT)) != 0,
            n: (value & (1 << FlagsRegister::N_BIT)) != 0,
            h: (value & (1 << FlagsRegister::H_BIT)) != 0,
            c: (value & (1 << FlagsRegister::C_BIT)) != 0,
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
        assert_eq!(r.get_bc(), 0xBEEF);
    }

    #[test]
    fn af_drops_low_nibble_of_f() {
        let mut r = Registers::default();
        r.set_af(0x12FF);
        assert_eq!(r.get_af(), 0x12F0);
    }
}
