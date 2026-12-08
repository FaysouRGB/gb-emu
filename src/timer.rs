#[derive(Default)]
pub(crate) struct Timer {
    counter: u16,
    tima: u8,
    tma: u8,
    tac: u8,
    reload_in: u8,
    just_reloaded: bool,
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
        let before = self.signal();
        match address {
            0xFF04 => self.counter = 0,
            0xFF05 => {
                if !self.just_reloaded {
                    self.tima = value;
                    self.reload_in = 0;
                }
            }
            0xFF06 => {
                self.tma = value;
                if self.just_reloaded {
                    self.tima = value;
                }
            }
            0xFF07 => self.tac = value & 0b111,
            _ => unreachable!(),
        }
        self.check_falling_edge(before);
    }

    pub(crate) fn tick(&mut self, cycles: u8) -> bool {
        let mut interrupt = false;
        self.just_reloaded = false;
        for _ in 0..cycles {
            if self.reload_in > 0 {
                self.reload_in -= 1;
                if self.reload_in == 0 {
                    self.tima = self.tma;
                    self.just_reloaded = true;
                    interrupt = true;
                }
            }

            let before = self.signal();
            self.counter = self.counter.wrapping_add(1);
            self.check_falling_edge(before);
        }
        interrupt
    }

    pub(crate) fn div_apu_bit(&self) -> bool {
        self.counter & (1 << 12) != 0
    }

    fn signal(&self) -> bool {
        let mask = match self.tac & 0b11 {
            0 => 1 << 9,
            1 => 1 << 3,
            2 => 1 << 5,
            _ => 1 << 7,
        };
        self.tac & 0b100 != 0 && self.counter & mask != 0
    }

    fn check_falling_edge(&mut self, before: bool) {
        if before && !self.signal() {
            let (value, overflow) = self.tima.overflowing_add(1);
            self.tima = value;
            if overflow {
                self.reload_in = 4;
            }
        }
    }
}
