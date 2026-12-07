use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum Button {
    Right,
    Left,
    Up,
    Down,
    A,
    B,
    Select,
    Start,
}

pub(crate) struct Joypad {
    select: u8,
    dpad: u8,
    buttons: u8,
}

impl Default for Joypad {
    fn default() -> Self {
        Self {
            select: 0x30,
            dpad: 0,
            buttons: 0,
        }
    }
}

impl Joypad {
    pub(crate) fn read(&self) -> u8 {
        let mut pressed = 0;
        if self.select & 0x10 == 0 {
            pressed |= self.dpad;
        }
        if self.select & 0x20 == 0 {
            pressed |= self.buttons;
        }
        0xC0 | self.select | (!pressed & 0x0F)
    }

    pub(crate) fn write(&mut self, value: u8) {
        self.select = value & 0x30;
    }

    pub(crate) fn set(&mut self, button: Button, pressed: bool) -> bool {
        let index = button as u8;
        let bit = 1 << (index % 4);
        let group = if index < 4 {
            &mut self.dpad
        } else {
            &mut self.buttons
        };
        let was_pressed = *group & bit != 0;
        if pressed {
            *group |= bit;
        } else {
            *group &= !bit;
        }
        pressed && !was_pressed
    }
}
