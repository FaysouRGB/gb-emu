pub(crate) const WIDTH: usize = 160;
pub(crate) const HEIGHT: usize = 144;
/// The first line after turning the LCD on is 4 dots shorter.
const LCD_ON_DOT: u16 = 4;

#[derive(Clone, Copy)]
pub(crate) enum OamBug {
    Read,
    Write,
    ReadInc,
}

pub(crate) struct Ppu {
    framebuffer: [u8; WIDTH * HEIGHT],
    vram: [u8; 0x2000],
    oam: [u8; 0xA0],
    dot: u16,
    ly: u8,
    lcdc: u8,
    stat_select: u8,
    stat_line_prev: bool,
    scy: u8,
    scx: u8,
    lyc: u8,
    bgp: u8,
    obp0: u8,
    obp1: u8,
    wy: u8,
    wx: u8,
    window_line: u8,
}

impl Default for Ppu {
    fn default() -> Self {
        Self {
            framebuffer: [0; WIDTH * HEIGHT],
            vram: [0; 0x2000],
            oam: [0; 0xA0],
            dot: 0,
            ly: 0,
            lcdc: 0x91, // LCD on, background on, tiles at 0x8000
            stat_select: 0,
            stat_line_prev: false,
            scy: 0,
            scx: 0,
            lyc: 0,
            bgp: 0xFC,
            obp0: 0,
            obp1: 0,
            wy: 0,
            wx: 0,
            window_line: 0,
        }
    }
}

impl Ppu {
    pub(crate) fn framebuffer(&self) -> &[u8] {
        &self.framebuffer
    }

    fn render_line(&mut self) {
        let y = self.ly as usize;
        let bg_ids = self.background_line();
        for x in 0..WIDTH {
            self.framebuffer[y * WIDTH + x] = if self.lcdc & 0x01 != 0 {
                Self::shade(self.bgp, bg_ids[x])
            } else {
                0
            };
        }
        if self.lcdc & 0x02 != 0 {
            self.draw_sprites(&bg_ids);
        }
    }

    fn background_line(&mut self) -> [u8; WIDTH] {
        let mut ids = [0; WIDTH];
        if self.lcdc & 0x01 == 0 {
            return ids;
        }
        let bg_map = if self.lcdc & 0x08 != 0 {
            0x1C00
        } else {
            0x1800
        };
        let win_map = if self.lcdc & 0x40 != 0 {
            0x1C00
        } else {
            0x1800
        };
        let window_on_line = self.lcdc & 0x20 != 0 && self.ly >= self.wy && self.wx <= 166;
        let bg_y = self.ly.wrapping_add(self.scy) as usize;
        for (x, id) in ids.iter_mut().enumerate() {
            *id = if window_on_line && x + 7 >= self.wx as usize {
                self.map_pixel(win_map, x + 7 - self.wx as usize, self.window_line as usize)
            } else {
                let bg_x = (x as u8).wrapping_add(self.scx) as usize;
                self.map_pixel(bg_map, bg_x, bg_y)
            };
        }
        if window_on_line {
            self.window_line += 1;
        }
        ids
    }

    fn draw_sprites(&mut self, bg_ids: &[u8; WIDTH]) {
        let height: i16 = if self.lcdc & 0x04 != 0 { 16 } else { 8 };
        let ly = self.ly as i16;

        let mut sprites: Vec<Sprite> = self
            .oam
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[y, x, tile, attrs]| Sprite { y, x, tile, attrs })
            .filter(|s| {
                let top = s.y as i16 - 16;
                ly >= top && ly < top + height
            })
            .take(10)
            .collect();

        sprites.sort_by_key(|s| s.x);

        let y = self.ly as usize;
        for x in 0..WIDTH {
            for s in &sprites {
                let col = x as i16 - (s.x as i16 - 8);
                if !(0..8).contains(&col) {
                    continue;
                }
                let mut row = ly - (s.y as i16 - 16);
                if s.attrs & 0x40 != 0 {
                    row = height - 1 - row;
                }
                let col = if s.attrs & 0x20 != 0 { 7 - col } else { col };
                let tile = if height == 16 { s.tile & 0xFE } else { s.tile };
                let id = self.tile_pixel(tile as usize, col as usize, row as usize);
                if id == 0 {
                    continue;
                }
                let hidden = s.attrs & 0x80 != 0 && bg_ids[x] != 0;
                if !hidden {
                    let palette = if s.attrs & 0x10 != 0 {
                        self.obp1
                    } else {
                        self.obp0
                    };
                    self.framebuffer[y * WIDTH + x] = Self::shade(palette, id);
                }
                break;
            }
        }
    }

    fn map_pixel(&self, map_base: usize, px: usize, py: usize) -> u8 {
        let tile = self.tile_number(self.vram[map_base + (py / 8) * 32 + px / 8]);
        self.tile_pixel(tile, px % 8, py % 8)
    }

    fn tile_number(&self, index: u8) -> usize {
        if self.lcdc & 0x10 != 0 {
            index as usize
        } else {
            (256 + index as i8 as i16) as usize
        }
    }

    fn mode(&self) -> u8 {
        if !self.lcd_on() {
            0
        } else if self.ly >= 144 {
            1
        } else if self.dot < 80 {
            2
        } else if self.dot < 252 {
            3
        } else {
            0
        }
    }

    fn tile_pixel(&self, tile: usize, x: usize, y: usize) -> u8 {
        let addr = tile * 16 + y * 2;
        let lo = self.vram[addr];
        let hi = self.vram[addr + 1];
        let bit = 7 - x;
        (((hi >> bit) & 1) << 1) | ((lo >> bit) & 1)
    }

    fn shade(palette: u8, color_id: u8) -> u8 {
        let shift = color_id * 2;
        (palette >> shift) & 0b11
    }

    fn stat_line(&self) -> bool {
        let mode = self.mode();
        (self.stat_select & 0x08 != 0 && mode == 0)
            || (self.stat_select & 0x10 != 0 && mode == 1)
            || (self.stat_select & 0x20 != 0 && mode == 2)
            || (self.stat_select & 0x40 != 0 && self.ly == self.lyc)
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
            0x8000..=0x9FFF => self.vram[(address - 0x8000) as usize],
            0xFE00..=0xFE9F => self.oam[(address - 0xFE00) as usize],
            _ => unreachable!(),
        }
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        match address {
            0xFF40 => {
                let was_on = self.lcd_on();
                self.lcdc = value;
                if was_on && !self.lcd_on() {
                    // Turning the LCD off resets the PPU to the top of the screen.
                    self.dot = 0;
                    self.ly = 0;
                }
                if !was_on && self.lcd_on() {
                    self.dot = LCD_ON_DOT;
                }
            }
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
            0x8000..=0x9FFF => self.vram[(address - 0x8000) as usize] = value,
            0xFE00..=0xFE9F => self.oam[(address - 0xFE00) as usize] = value,
            _ => unreachable!(),
        }
    }

    pub(crate) fn oam_bug(&mut self, kind: OamBug) {
        if self.mode() != 2 {
            return;
        }
        let row = (self.dot / 4) as usize;
        if row == 0 || row >= 20 {
            return;
        }
        if let OamBug::ReadInc = kind
            && (4..19).contains(&row)
        {
            let a = self.oam_word(row - 2, 0);
            let b = self.oam_word(row - 1, 0);
            let c = self.oam_word(row, 0);
            let d = self.oam_word(row - 1, 2);
            self.set_oam_word(row - 1, 0, (b & (a | c | d)) | (a & c & d));
            self.copy_oam_row(row - 1, row);
            self.copy_oam_row(row - 1, row - 2);
        }
        let a = self.oam_word(row, 0);
        let b = self.oam_word(row - 1, 0);
        let c = self.oam_word(row - 1, 2);
        let first = match kind {
            OamBug::Write => ((a ^ c) & (b ^ c)) ^ c,
            OamBug::Read | OamBug::ReadInc => b | (a & c),
        };
        self.set_oam_word(row, 0, first);
        self.oam
            .copy_within((row - 1) * 8 + 2..row * 8, row * 8 + 2);
    }

    fn oam_word(&self, row: usize, word: usize) -> u16 {
        let i = row * 8 + word * 2;
        u16::from_le_bytes([self.oam[i], self.oam[i + 1]])
    }

    fn set_oam_word(&mut self, row: usize, word: usize, value: u16) {
        let i = row * 8 + word * 2;
        self.oam[i..i + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn copy_oam_row(&mut self, from: usize, to: usize) {
        self.oam.copy_within(from * 8..from * 8 + 8, to * 8);
    }

    fn lcd_on(&self) -> bool {
        self.lcdc & 0x80 != 0
    }

    pub(crate) fn tick(&mut self, cycles: u8) -> u8 {
        let mut interrupts = 0;
        if !self.lcd_on() {
            return 0;
        }
        for _ in 0..cycles {
            self.dot += 1;
            if self.dot == 252 && self.ly < 144 {
                self.render_line();
            }
            if self.dot == 456 {
                self.dot = 0;
                self.ly = (self.ly + 1) % 154;
                if self.ly == 144 {
                    interrupts |= 0b01; // VBlank
                    self.window_line = 0;
                }
            }
            let line = self.stat_line();
            if line && !self.stat_line_prev {
                interrupts |= 0b10; // STAT: rising edge
            }
            self.stat_line_prev = line;
        }
        interrupts
    }
}

#[derive(Clone, Copy)]
struct Sprite {
    y: u8,
    x: u8,
    tile: u8,
    attrs: u8,
}
