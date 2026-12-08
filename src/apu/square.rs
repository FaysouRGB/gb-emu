const DUTY: [u8; 4] = [
    0b0000_0001, // 12.5%
    0b1000_0001, // 25%
    0b1000_0111, // 50%
    0b0111_1110, // 75%
];

use super::length::Length;

#[derive(Default)]
pub(super) struct Square {
    pub(super) enabled: bool,
    dac_on: bool,
    duty: u8,
    duty_pos: u8,
    freq: u16,
    timer: u16,
    pub(super) length: Length<64>,
    nrx2: u8,
    volume: u8,
    env_timer: u8,
    sweep_period: u8,
    sweep_negate: bool,
    sweep_shift: u8,
    sweep_timer: u8,
    sweep_enabled: bool,
    shadow_freq: u16,
    negate_used: bool,
}

impl Square {
    pub(super) fn write(&mut self, offset: u16, value: u8, next_clocks_length: bool) {
        match offset {
            0 => {
                self.duty = value >> 6;
                self.length.load((value & 0x3F) as u16);
            }
            1 => {
                self.nrx2 = value;
                self.dac_on = value & 0xF8 != 0;
                if !self.dac_on {
                    self.enabled = false;
                }
            }
            2 => self.freq = (self.freq & 0x700) | value as u16,
            3 => {
                self.freq = (self.freq & 0xFF) | ((value as u16 & 0b111) << 8);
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

    pub(super) fn write_sweep(&mut self, value: u8) {
        self.sweep_period = (value >> 4) & 0b111;
        self.sweep_negate = value & 0b1000 != 0;
        self.sweep_shift = value & 0b111;
        if self.negate_used && !self.sweep_negate {
            self.enabled = false;
        }
    }

    fn sweep_calc(&mut self) -> u16 {
        let delta = self.shadow_freq >> self.sweep_shift;
        let new = if self.sweep_negate {
            self.negate_used = true;
            self.shadow_freq - delta
        } else {
            self.shadow_freq + delta
        };
        if new > 2047 {
            self.enabled = false;
        }
        new
    }

    fn trigger(&mut self, next_clocks_length: bool) {
        self.enabled = self.dac_on;
        self.timer = (2048 - self.freq) * 4;
        self.length.trigger(next_clocks_length);
        self.volume = self.nrx2 >> 4;
        self.env_timer = self.nrx2 & 0b111;
        self.shadow_freq = self.freq;
        self.sweep_timer = if self.sweep_period == 0 {
            8
        } else {
            self.sweep_period
        };
        self.sweep_enabled = self.sweep_period != 0 || self.sweep_shift != 0;
        self.negate_used = false;
        if self.sweep_shift != 0 {
            self.sweep_calc();
        }
    }

    pub(super) fn clock_sweep(&mut self) {
        self.sweep_timer = self.sweep_timer.saturating_sub(1);
        if self.sweep_timer > 0 {
            return;
        }
        self.sweep_timer = if self.sweep_period == 0 {
            8
        } else {
            self.sweep_period
        };
        if !self.sweep_enabled || self.sweep_period == 0 {
            return;
        }
        let new = self.sweep_calc();
        if new <= 2047 && self.sweep_shift != 0 {
            self.freq = new;
            self.shadow_freq = new;
            self.sweep_calc();
        }
    }

    pub(super) fn tick(&mut self, cycles: u8) {
        for _ in 0..cycles {
            self.timer = self.timer.saturating_sub(1);
            if self.timer == 0 {
                self.timer = (2048 - self.freq) * 4;
                self.duty_pos = (self.duty_pos + 1) & 7;
            }
        }
    }

    pub(super) fn clock_length(&mut self) {
        if self.length.clock() {
            self.enabled = false;
        }
    }

    pub(super) fn power_off(&mut self) {
        let counter = self.length.counter;
        *self = Self::default();
        self.length.counter = counter;
    }

    pub(super) fn clock_envelope(&mut self) {
        let period = self.nrx2 & 0b111;
        if period == 0 {
            return;
        }
        self.env_timer = self.env_timer.saturating_sub(1);
        if self.env_timer == 0 {
            self.env_timer = period;
            let up = self.nrx2 & 0b1000 != 0;
            if up && self.volume < 15 {
                self.volume += 1;
            } else if !up && self.volume > 0 {
                self.volume -= 1;
            }
        }
    }

    pub(super) fn output(&self) -> u8 {
        if !self.enabled {
            return 0;
        }
        ((DUTY[self.duty as usize] >> (7 - self.duty_pos)) & 1) * self.volume
    }
}
