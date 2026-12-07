#[derive(Default)]
pub(crate) struct Ppu {
    dot: u16,
    ly: u8,
    lcdc: u8,
    stat_select: u8,
    scy: u8,
    scx: u8,
    lyc: u8,
    bgp: u8,
    obp0: u8,
    obp1: u8,
    wy: u8,
    wx: u8,
}

impl Ppu {
    fn mode(&self) -> u8 {
        if self.ly >= 144 {
            1
        } else if self.dot < 80 {
            2
        } else if self.dot < 252 {
            3
        } else {
            0
        }
    }

    pub(crate) fn read(&self, address: u16) -> u8 {
        match address {
            0xFF40 => self.lcdc,
            0xFF41 => {
                let coincidence = ((self.ly == self.lyc) as u8) << 2;
                0x80 | self.stat_select | coincidence | self.mode()
            }
            0xFF42 => self.scy,
            0xFF43 => self.scx,
            0xFF44 => self.ly,
            0xFF45 => self.lyc,
            0xFF47 => self.bgp,
            0xFF48 => self.obp0,
            0xFF49 => self.obp1,
            0xFF4A => self.wy,
            0xFF4B => self.wx,
            _ => unreachable!(),
        }
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        match address {
            0xFF40 => self.lcdc = value,
            0xFF41 => self.stat_select = value & 0x78,
            0xFF42 => self.scy = value,
            0xFF43 => self.scx = value,
            0xFF44 => {}
            0xFF45 => self.lyc = value,
            0xFF47 => self.bgp = value,
            0xFF48 => self.obp0 = value,
            0xFF49 => self.obp1 = value,
            0xFF4A => self.wy = value,
            0xFF4B => self.wx = value,
            _ => unreachable!(),
        }
    }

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
}
