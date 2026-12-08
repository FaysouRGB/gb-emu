use super::envelope::Envelope;
use super::length::Length;

const DIVISORS: [u32; 8] = [8, 16, 32, 48, 64, 80, 96, 112];

#[derive(Default)]
pub(super) struct Noise {
    pub(super) enabled: bool,
    pub(super) length: Length<64>,
    envelope: Envelope,
    nr43: u8,
    timer: u32,
    lfsr: u16,
}

impl Noise {
    pub(super) fn write(&mut self, offset: u16, value: u8, next_clocks_length: bool) {
        match offset {
            0 => self.length.load((value & 0x3F) as u16),
            1 => {
                self.envelope.write(value);
                if !self.envelope.dac_on() {
                    self.enabled = false;
                }
            }
            2 => self.nr43 = value,
            3 => {
                if self.length.write_control(value, next_clocks_length) {
                    self.enabled = false;
                }
                if value & 0x80 != 0 {
                    self.trigger(next_clocks_length);
                }
            }
            _ => unreachable!(),
        }
    }

    pub(super) fn tick(&mut self, cycles: u8) {
        for _ in 0..cycles {
            self.timer = self.timer.saturating_sub(1);
            if self.timer == 0 {
                self.timer = self.period();
                let bit = (self.lfsr ^ (self.lfsr >> 1)) & 1;
                self.lfsr = (self.lfsr >> 1) | (bit << 14);
                if self.nr43 & 0b1000 != 0 {
                    self.lfsr = (self.lfsr & !(1 << 6)) | (bit << 6);
                }
            }
        }
    }

    pub(super) fn clock_length(&mut self) {
        if self.length.clock() {
            self.enabled = false;
        }
    }

    pub(super) fn clock_envelope(&mut self) {
        self.envelope.clock();
    }

    pub(super) fn power_off(&mut self) {
        let counter = self.length.counter;
        *self = Self::default();
        self.length.counter = counter;
    }

    pub(super) fn output(&self) -> u8 {
        if !self.enabled {
            return 0;
        }
        (!self.lfsr & 1) as u8 * self.envelope.volume()
    }

    fn trigger(&mut self, next_clocks_length: bool) {
        self.enabled = self.envelope.dac_on();
        self.length.trigger(next_clocks_length);
        self.envelope.trigger();
        self.timer = self.period();
        self.lfsr = 0x7FFF;
    }

    fn period(&self) -> u32 {
        DIVISORS[(self.nr43 & 0b111) as usize] << (self.nr43 >> 4)
    }
}
