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
