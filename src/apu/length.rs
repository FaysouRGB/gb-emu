#[derive(Default)]
pub(super) struct Length<const MAX: u16> {
    pub(super) counter: u16,
    enabled: bool,
}

impl<const MAX: u16> Length<MAX> {
    pub(super) fn load(&mut self, value: u16) {
        self.counter = MAX - value;
    }

    pub(super) fn clock(&mut self) -> bool {
        if self.enabled && self.counter > 0 {
            self.counter -= 1;
            return self.counter == 0;
        }
        false
    }

    pub(super) fn write_control(&mut self, value: u8, next_clocks: bool) -> bool {
        let was_enabled = self.enabled;
        self.enabled = value & 0x40 != 0;
        if !was_enabled && self.enabled && !next_clocks && self.counter > 0 {
            self.counter -= 1;
            return self.counter == 0 && value & 0x80 == 0;
        }
        false
    }

    pub(super) fn trigger(&mut self, next_clocks: bool) {
        if self.counter == 0 {
            self.counter = MAX;
            if self.enabled && !next_clocks {
                self.counter -= 1;
            }
        }
    }
}
