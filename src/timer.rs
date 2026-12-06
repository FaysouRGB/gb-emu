#[derive(Default)]
pub(crate) struct Timer {
    counter: u16,
    tima: u8,
    tma: u8,
    tac: u8,
}

impl Timer {
    pub(crate) fn read(&self, address: u16) -> u8 {
        match address {
            0xFF04 => (self.counter >> 8) as u8,
            0xFF05 => self.tima,
            0xFF06 => self.tma,
            0xFF07 => self.tac | 0xF8,
            _ => unreachable!(),
        }
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        match address {
            0xFF04 => self.counter = 0,
            0xFF05 => self.tima = value,
            0xFF06 => self.tma = value,
            0xFF07 => self.tac = value & 0b111,
            _ => unreachable!(),
        }
    }

    pub(crate) fn tick(&mut self, cycles: u8) -> bool {
        let mut interrupt = false;
        for _ in 0..cycles {
            let old = self.counter;
            self.counter = self.counter.wrapping_add(1);

            if self.tac & 0b100 == 0 {
                continue;
            }
            let mask = match self.tac & 0b11 {
                0 => 1 << 9,
                1 => 1 << 3,
                2 => 1 << 5,
                _ => 1 << 7,
            };

            if old & mask != 0 && self.counter & mask == 0 {
                let (value, overflow) = self.tima.overflowing_add(1);
                if overflow {
                    self.tima = self.tma;
                    interrupt = true;
                } else {
                    self.tima = value;
                }
            }
        }
        interrupt
    }
}
