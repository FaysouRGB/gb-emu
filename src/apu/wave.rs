use super::length::Length;

const TRIGGER_DELAY: u16 = 6;
const CORRUPT_AT: u16 = 2;
const ACCESS_WINDOW: u8 = 1;

#[derive(Default)]
pub(super) struct Wave {
    pub(super) enabled: bool,
    dac_on: bool,
    pub(super) length: Length<256>,
    volume_code: u8,
    freq: u16,
    timer: u16,
    position: u8,
    sample: u8,
    sample_age: u8,
}

impl Wave {
    pub(super) fn write(
        &mut self,
        offset: u16,
        value: u8,
        next_clocks_length: bool,
        wave_ram: &mut [u8; 16],
    ) {
        match offset {
            0 => {
                self.dac_on = value & 0x80 != 0;
                if !self.dac_on {
                    self.enabled = false;
                }
            }
            1 => self.length.load(value as u16),
            2 => self.volume_code = (value >> 5) & 0b11,
            3 => self.freq = (self.freq & 0x700) | value as u16,
            4 => {
                self.freq = (self.freq & 0xFF) | ((value as u16 & 0b111) << 8);
                if self.length.write_control(value, next_clocks_length) {
                    self.enabled = false;
                }
                if value & 0x80 != 0 {
                    self.trigger(next_clocks_length, wave_ram);
                }
            }
            _ => unreachable!(),
        }
    }

    pub(super) fn tick(&mut self, cycles: u8, wave_ram: &[u8; 16]) {
        for _ in 0..cycles {
            self.sample_age = self.sample_age.saturating_add(1);
            self.timer = self.timer.saturating_sub(1);
            if self.timer == 0 {
                self.timer = (2048 - self.freq) * 2;
                self.position = (self.position + 1) & 31;
                self.sample_age = 0;
                let byte = wave_ram[(self.position / 2) as usize];
                self.sample = if self.position.is_multiple_of(2) {
                    byte >> 4
                } else {
                    byte & 0x0F
                };
            }
        }
    }

    pub(super) fn clock_length(&mut self) {
        if self.length.clock() {
            self.enabled = false;
        }
    }

    /// Power-off resets everything except the length counter (DMG).
    pub(super) fn power_off(&mut self) {
        let counter = self.length.counter;
        *self = Self::default();
        self.length.counter = counter;
    }

    /// Which wave RAM byte the CPU reaches at FF30-FF3F. While playing, every address hits
    /// the byte being played, and on DMG only right after the channel fetched it.
    pub(super) fn ram_index(&self, offset: usize) -> Option<usize> {
        if !self.enabled {
            Some(offset)
        } else if self.sample_age < ACCESS_WINDOW {
            Some((self.position / 2) as usize)
        } else {
            None
        }
    }

    pub(super) fn output(&self) -> u8 {
        if !self.enabled {
            return 0;
        }
        match self.volume_code {
            0 => 0,
            1 => self.sample,
            2 => self.sample >> 1,
            _ => self.sample >> 2,
        }
    }

    fn trigger(&mut self, next_clocks_length: bool, wave_ram: &mut [u8; 16]) {
        // DMG bug: retriggering right as the channel fetches a byte corrupts wave RAM.
        if self.enabled && self.timer == CORRUPT_AT {
            let byte = (((self.position + 1) & 31) / 2) as usize;
            if byte < 4 {
                wave_ram[0] = wave_ram[byte];
            } else {
                let start = byte & !3;
                wave_ram.copy_within(start..start + 4, 0);
            }
        }
        self.enabled = self.dac_on;
        self.length.trigger(next_clocks_length);
        self.timer = (2048 - self.freq) * 2 + TRIGGER_DELAY;
        self.position = 0;
    }
}
