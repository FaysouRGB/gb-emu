#[derive(Default)]
pub(crate) struct Ppu {
    dot: u16,
    ly: u8,
}

impl Ppu {
    pub(crate) fn tick(&mut self, cycles: u8) -> bool {
        let mut vblank = false;
        for _ in 0..cycles {
            self.dot += 1;
            if self.dot == 456 {
                self.dot = 0;
                self.ly = (self.ly + 1) % 154;
                if self.ly == 144 {
                    vblank = true;
                }
            }
        }

        vblank
    }

    pub(crate) fn ly(&self) -> u8 {
        self.ly
    }
}
