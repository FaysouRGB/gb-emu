use super::registers::Flags;

pub(super) fn add(a: u8, value: u8, f: &mut Flags) -> u8 {
    let (result, carry) = a.overflowing_add(value);
    f.z = result == 0;
    f.n = false;
    f.h = (a & 0x0F) + (value & 0x0F) > 0x0F;
    f.c = carry;
    result
}

pub(super) fn adc(a: u8, value: u8, f: &mut Flags) -> u8 {
    let carry_in = f.c as u8;
    let result = a.wrapping_add(value).wrapping_add(carry_in);
    f.z = result == 0;
    f.n = false;
    f.h = (a & 0x0F) + (value & 0x0F) + carry_in > 0x0F;
    f.c = (a as u16) + (value as u16) + (carry_in as u16) > 0xFF;
    result
}

pub(super) fn sub(a: u8, value: u8, f: &mut Flags) -> u8 {
    let result = a.wrapping_sub(value);
    f.z = result == 0;
    f.n = true;
    f.h = (a & 0x0F) < (value & 0x0F);
    f.c = a < value;
    result
}

pub(super) fn sbc(a: u8, value: u8, f: &mut Flags) -> u8 {
    let carry_in = f.c as u8;
    let result = a.wrapping_sub(value).wrapping_sub(carry_in);
    f.z = result == 0;
    f.n = true;
    f.h = (a & 0x0F) < (value & 0x0F) + carry_in;
    f.c = (a as u16) < (value as u16) + (carry_in as u16);
    result
}

pub(super) fn and(a: u8, value: u8, f: &mut Flags) -> u8 {
    let result = a & value;
    *f = Flags {
        z: result == 0,
        n: false,
        h: true,
        c: false,
    };
    result
}

pub(super) fn xor(a: u8, value: u8, f: &mut Flags) -> u8 {
    let result = a ^ value;
    *f = Flags {
        z: result == 0,
        n: false,
        h: false,
        c: false,
    };
    result
}

pub(super) fn or(a: u8, value: u8, f: &mut Flags) -> u8 {
    let result = a | value;
    *f = Flags {
        z: result == 0,
        n: false,
        h: false,
        c: false,
    };
    result
}

pub(super) fn inc(value: u8, f: &mut Flags) -> u8 {
    let result = value.wrapping_add(1);
    f.z = result == 0;
    f.n = false;
    f.h = (value & 0x0F) + 1 > 0x0F;
    result
}

pub(super) fn dec(value: u8, f: &mut Flags) -> u8 {
    let result = value.wrapping_sub(1);
    f.z = result == 0;
    f.n = true;
    f.h = (value & 0x0F) == 0;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_overflow_sets_zero_half_and_carry() {
        let mut f = Flags::default();
        assert_eq!(add(0xFF, 0x01, &mut f), 0x00);
        assert_eq!(
            f,
            Flags {
                z: true,
                n: false,
                h: true,
                c: true
            }
        );
    }

    #[test]
    fn adc_uses_carry_in() {
        let mut f = Flags {
            c: true,
            ..Flags::default()
        };
        assert_eq!(adc(0x0E, 0x01, &mut f), 0x10);
        assert!(f.h);
        assert!(!f.c);
    }

    #[test]
    fn sub_borrow_sets_carry_and_half() {
        let mut f = Flags::default();
        assert_eq!(sub(0x10, 0x01, &mut f), 0x0F);
        assert_eq!(
            f,
            Flags {
                z: false,
                n: true,
                h: true,
                c: false
            }
        );
        sub(0x00, 0x01, &mut f);
        assert!(f.c);
    }

    #[test]
    fn sbc_uses_carry_in() {
        let mut f = Flags {
            c: true,
            ..Flags::default()
        };
        assert_eq!(sbc(0x01, 0x00, &mut f), 0x00);
        assert!(f.z);
    }

    #[test]
    fn and_always_sets_half_carry() {
        let mut f = Flags::default();
        assert_eq!(and(0xF0, 0x0F, &mut f), 0x00);
        assert_eq!(
            f,
            Flags {
                z: true,
                n: false,
                h: true,
                c: false
            }
        );
    }

    #[test]
    fn inc_wraps_and_keeps_carry() {
        let mut f = Flags {
            c: true,
            ..Flags::default()
        };
        assert_eq!(inc(0xFF, &mut f), 0x00);
        assert!(f.z && f.h && !f.n);
        assert!(f.c);
    }

    #[test]
    fn dec_half_borrow_and_keeps_carry() {
        let mut f = Flags {
            c: true,
            ..Flags::default()
        };
        assert_eq!(dec(0x10, &mut f), 0x0F);
        assert!(f.h && f.n && !f.z);
        assert!(f.c);
    }

    #[test]
    fn dec_to_zero_sets_z() {
        let mut f = Flags::default();
        assert_eq!(dec(0x01, &mut f), 0x00);
        assert!(f.z);
    }
}
