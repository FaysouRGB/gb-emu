mod length;
mod noise;
mod square;
mod wave;

use noise::Noise;
use square::Square;
use wave::Wave;

const READ_MASK: [u8; 0x20] = [
    0x80, 0x3F, 0x00, 0xFF, 0xBF, // NR10-NR14 (channel 1)
    0xFF, 0x3F, 0x00, 0xFF, 0xBF, // FF15 unused, NR21-NR24 (channel 2)
    0x7F, 0xFF, 0x9F, 0xFF, 0xBF, // NR30-NR34 (channel 3)
    0xFF, 0xFF, 0x00, 0x00, 0xBF, // FF1F unused, NR41-NR44 (channel 4)
    0x00, 0x00, 0x70, // NR50, NR51, NR52
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, // FF27-FF2F unused
];

const CPU_HZ: u32 = 4194304;

#[derive(Default)]
pub(crate) struct Apu {
    regs: [u8; 0x20],
    wave_ram: [u8; 16],
    powered: bool,
    frame_step: u8,
    ch1: Square,
    ch2: Square,
    ch3: Wave,
    ch4: Noise,
    sample_rate: u32,
    sample_timer: u32,
    samples: Vec<f32>,
    hp_left: f32,
    hp_right: f32,
    hp_factor: f32,
}

impl Apu {
    pub(crate) fn read(&self, address: u16) -> u8 {
        match address {
            0xFF26 => {
                (self.powered as u8) << 7
                    | 0x70
                    | (self.ch2.enabled as u8) << 1
                    | self.ch1.enabled as u8
                    | (self.ch3.enabled as u8) << 2
                    | (self.ch4.enabled as u8) << 3
            }
            0xFF10..=0xFF2F => {
                self.regs[(address - 0xFF10) as usize] | READ_MASK[(address - 0xFF10) as usize]
            }
            0xFF30..=0xFF3F => match self.ch3.ram_index((address - 0xFF30) as usize) {
                Some(i) => self.wave_ram[i],
                None => 0xFF,
            },
            _ => unreachable!(),
        }
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        match address {
            0xFF26 => {
                let on = value & 0x80 != 0;
                if self.powered && !on {
                    self.regs = [0; 0x20];
                    self.ch1.power_off();
                    self.ch2.power_off();
                    self.ch3.power_off();
                    self.ch4.power_off();
                }
                if !self.powered && on {
                    self.frame_step = 0;
                }
                self.powered = on;
            }
            0xFF30..=0xFF3F => {
                if let Some(i) = self.ch3.ram_index((address - 0xFF30) as usize) {
                    self.wave_ram[i] = value;
                }
            }

            _ if !self.powered => match address {
                0xFF11 => self.ch1.length.load((value & 0x3F) as u16),
                0xFF16 => self.ch2.length.load((value & 0x3F) as u16),
                0xFF1B => self.ch3.length.load(value as u16),
                0xFF20 => self.ch4.length.load((value & 0x3F) as u16),
                _ => {}
            },
            0xFF10..=0xFF2F => {
                self.regs[(address - 0xFF10) as usize] = value;
                let next = self.frame_step.is_multiple_of(2);
                match address {
                    0xFF10 => self.ch1.write_sweep(value),
                    0xFF11..=0xFF14 => self.ch1.write(address - 0xFF11, value, next),
                    0xFF16..=0xFF19 => self.ch2.write(address - 0xFF16, value, next),
                    0xFF1A..=0xFF1E => {
                        self.ch3
                            .write(address - 0xFF1A, value, next, &mut self.wave_ram)
                    }
                    0xFF20..=0xFF23 => self.ch4.write(address - 0xFF20, value, next),
                    _ => {}
                }
            }
            _ => unreachable!(),
        }
    }

    pub(crate) fn tick(&mut self, cycles: u8) {
        if self.powered {
            self.ch2.tick(cycles);
            self.ch1.tick(cycles);
            self.ch3.tick(cycles, &self.wave_ram);
            self.ch4.tick(cycles);
        }
        if self.sample_rate == 0 {
            return;
        }
        self.sample_timer += self.sample_rate * cycles as u32;
        while self.sample_timer >= CPU_HZ {
            self.sample_timer -= CPU_HZ;
            self.push_sample();
        }
    }

    fn push_sample(&mut self) {
        let outputs = [
            self.ch1.output(),
            self.ch2.output(),
            self.ch3.output(),
            self.ch4.output(),
        ];
        let nr50 = self.regs[0x14];
        let nr51 = self.regs[0x15];

        let (mut left, mut right) = (0.0, 0.0);
        for (i, &out) in outputs.iter().enumerate() {
            let v = out as f32 / 15.0;
            if nr51 & (1 << (i + 4)) != 0 {
                left += v;
            }
            if nr51 & (1 << i) != 0 {
                right += v;
            }
        }

        let left_vol = ((nr50 >> 4) & 0b111) as f32 + 1.0;
        let right_vol = (nr50 & 0b111) as f32 + 1.0;
        let left = left / 4.0 * left_vol / 8.0;
        let right = right / 4.0 * right_vol / 8.0;
        let left = high_pass(&mut self.hp_left, left, self.hp_factor);
        let right = high_pass(&mut self.hp_right, right, self.hp_factor);
        self.samples.push(left);
        self.samples.push(right);
    }

    pub(crate) fn set_sample_rate(&mut self, rate: u32) {
        self.sample_rate = rate;
        self.hp_factor = 0.999958f32.powf(CPU_HZ as f32 / rate as f32);
    }

    pub(crate) fn take_samples(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.samples)
    }

    pub(crate) fn clock_frame_sequencer(&mut self) {
        if !self.powered {
            return;
        }
        match self.frame_step {
            0 | 4 => self.clock_length(),
            2 | 6 => {
                self.clock_length();
                self.clock_sweep();
            }
            7 => self.clock_envelope(),
            _ => {}
        }
        self.frame_step = (self.frame_step + 1) & 7;
    }

    fn clock_length(&mut self) {
        self.ch1.clock_length();
        self.ch2.clock_length();
        self.ch3.clock_length();
        self.ch4.clock_length();
    }
    fn clock_sweep(&mut self) {
        self.ch1.clock_sweep();
        self.ch2.clock_sweep();
    }
    fn clock_envelope(&mut self) {
        self.ch1.clock_envelope();
        self.ch2.clock_envelope();
        self.ch4.clock_envelope();
    }
}

fn high_pass(charge: &mut f32, input: f32, factor: f32) -> f32 {
    let output = input - *charge;
    *charge = input - output * factor;
    output
}
