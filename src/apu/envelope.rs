#[derive(Default)]
pub(super) struct Envelope {
    register: u8,
    volume: u8,
    timer: u8,
}

impl Envelope {
    pub(super) fn write(&mut self, value: u8) {
        self.register = value;
    }

    pub(super) fn dac_on(&self) -> bool {
        self.register & 0xF8 != 0
    }

    pub(super) fn trigger(&mut self) {
        self.volume = self.register >> 4;
        self.timer = self.register & 0b111;
    }

    pub(super) fn clock(&mut self) {
        let period = self.register & 0b111;
        if period == 0 {
            return;
        }
        self.timer = self.timer.saturating_sub(1);
        if self.timer == 0 {
            self.timer = period;
            let up = self.register & 0b1000 != 0;
            if up && self.volume < 15 {
                self.volume += 1;
            } else if !up && self.volume > 0 {
                self.volume -= 1;
            }
        }
    }

    pub(super) fn volume(&self) -> u8 {
        self.volume
    }
}
