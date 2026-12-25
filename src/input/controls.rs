//! Input hub: keyboard maps, gamepads (with rumble), the web virtual pad; menu navigation.
use crate::gamepad::{PadInfo, PadKind, Pads};
mod nav_keys;
mod nav_repeat;
#[cfg(test)]
mod pad_labels_tests;
mod touch;
pub mod shortcuts;
use crate::gfx::*;
use crate::keybinds::KeyMap;
use shortcuts::Shortcuts;
use crate::ui::{hex, Face, Mark};
use ume_engine::input::k;

pub use touch::TouchPad;
use super::simple::Mapper;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Glyphs {
    Keyboard,
    Touch,
    Pad(PadKind),
}

pub fn face(g: Glyphs, keys: &KeyMap, bit: u32) -> Face {
    let blue = hex("#3a8cff");
    let red = hex("#ff4d6d");
    let dark = hex("#3b3552");
    let punch = bit & (k::X | k::Y | k::Z) != 0;
    match g {
        Glyphs::Touch => {
            let t = touch::label(bit);
            Face::chip(
                t,
                if punch {
                    blue
                } else if bit & (k::A | k::B | k::C) != 0 {
                    red
                } else {
                    hex("#ffb703")
                },
            )
        }
        Glyphs::Keyboard => {
            let i = crate::keybinds::ACTIONS.iter().position(|a| a.1 == bit);
            Face::key(
                i.map(|i| crate::keybinds::label(keys.slots[0][i]))
                    .unwrap_or("Esc"),
            )
        }
        Glyphs::Pad(PadKind::PlayStation) => match bit {
            k::X => Face::mark(Mark::Square, hex("#ff7ac8")),
            k::Y => Face::mark(Mark::Triangle, hex("#3ddc97")),
            k::A => Face::mark(Mark::Cross, hex("#7aa7ff")),
            k::B => Face::mark(Mark::Circle, hex("#ff5a6e")),
            k::Z => Face::chip("R1", dark),
            k::C => Face::chip("R2", dark),
            k::D2 => Face::chip("OPTIONS", dark),
            k::W => Face::chip("SELECT", dark),
            k::T => Face::chip("SELECT", dark),
            _ => Face::chip("OPTIONS", dark),
        },
        Glyphs::Pad(_) => match bit {
            k::X => Face::round("X", hex("#2f7bff")),
            k::Y => Face::round("Y", hex("#f5c400")),
            k::A => Face::round("A", hex("#3cb043")),
            k::B => Face::round("B", hex("#e53935")),
            k::Z => Face::chip("RB", dark),
            k::C => Face::chip("RT", dark),
            k::D2 => Face::chip("MENU", dark),
            k::W => Face::chip("SELECT", dark),
            k::T => Face::chip("SELECT", dark),
            _ => Face::chip("MENU", dark),
        },
    }
}

pub struct Controls {
    pub keys: KeyMap,
    pub pads: Pads,
    pub pad_info: Vec<PadInfo>,
    nav_repeat: nav_repeat::NavRepeat,
    pub menu_pressed: u32,
    pub touch: TouchPad,
    pending_nav: u32,
    pub glyphs: Glyphs,
    pub shortcuts: Shortcuts,
    pub simple_enabled: [bool; 2],
    simple_mappers: [Mapper; 2],
}

/// Keyboard bits for a slot from the (rebindable) map; a lone player also gets the fixed arrows + ZXCVBN layout as aliases.
fn kb_bits(keys: &KeyMap, slot: usize, solo: bool) -> u32 {
    let mut b = keys.bits(slot, is_key_down);
    if slot == 0 && solo {
        let mut map = |kc: KeyCode, bit: u32| {
            if is_key_down(kc) {
                b |= bit;
            }
        };
        map(KeyCode::Up, k::U);
        map(KeyCode::Down, k::D);
        map(KeyCode::Left, k::L);
        map(KeyCode::Right, k::R);
    }
    if slot == 0 {
        b |= shortcuts::key_bits(is_key_down);
    }
    b
}

fn pad_nav(b: u32) -> u32 {
    [(k::U, nav::UP), (k::D, nav::DOWN), (k::L, nav::LEFT), (k::R, nav::RIGHT), (k::A, nav::OK), (k::B, nav::BACK), (k::S, nav::START)]
        .iter()
        .filter(|(bit, _)| b & bit != 0)
        .fold(0, |m, (_, n)| m | n)
}

/// Menu actions
pub mod nav {
    pub const UP: u32 = 1;
    pub const DOWN: u32 = 2;
    pub const LEFT: u32 = 4;
    pub const RIGHT: u32 = 8;
    pub const OK: u32 = 16;
    pub const BACK: u32 = 32;
    pub const START: u32 = 64;
    pub const AUX: u32 = 128;
}

impl Controls {
    pub fn new(touch: bool) -> Self {
        Controls {
            keys: KeyMap::load(),
            pads: Pads::new(),
            pad_info: vec![],
            nav_repeat: Default::default(),
            menu_pressed: 0,
            touch: TouchPad::new(touch),
            pending_nav: 0,
            shortcuts: Shortcuts::load(),
            simple_enabled: [touch, false],
            simple_mappers: [Mapper::default(), Mapper::default()],
            glyphs: if touch {
                Glyphs::Touch
            } else {
                Glyphs::Keyboard
            },
        }
    }
    pub fn face(&self, bit: u32) -> Face {
        face(self.glyphs, &self.keys, bit)
    }
    pub fn update(&mut self) {
        let had_pads = !self.pad_info.is_empty();
        self.pad_info = self.pads.update();
        self.touch.update();
        let fallback = if self.touch.enabled {
            Glyphs::Touch
        } else {
            Glyphs::Keyboard
        };
        if let Some(p) = self.pad_info.iter().find(|p| p.bits != 0) {
            self.glyphs = Glyphs::Pad(p.kind);
        } else if !had_pads && !self.pad_info.is_empty() {
            self.glyphs = Glyphs::Pad(self.pad_info[0].kind);
        } else if self.keys.bits(0, is_key_down) != 0
            || is_key_down(KeyCode::Enter)
            || is_key_down(KeyCode::Escape)
        {
            self.glyphs = Glyphs::Keyboard;
        } else if self.touch.enabled
            && (self.touch.bits != 0 || is_mouse_button_pressed(MouseButton::Left))
        {
            self.glyphs = Glyphs::Touch;
        } else if self.pad_info.is_empty() && matches!(self.glyphs, Glyphs::Pad(_)) {
            self.glyphs = fallback;
        }
        let mut m = 0;
        let key = |ks: &[KeyCode]| ks.iter().any(|kc| is_key_down(*kc));
        if key(nav_keys::UP) {
            m |= nav::UP;
        }
        if key(nav_keys::DOWN) {
            m |= nav::DOWN;
        }
        if key(nav_keys::LEFT) {
            m |= nav::LEFT;
        }
        if key(nav_keys::RIGHT) {
            m |= nav::RIGHT;
        }
        if key(nav_keys::OK) {
            m |= nav::OK;
        }
        if key(nav_keys::BACK) {
            m |= nav::BACK;
        }
        if key(nav_keys::AUX) {
            m |= nav::AUX;
        }
        for b in self.pad_info.iter().map(|p| p.bits).chain([self.touch.bits]) {
            m |= pad_nav(b);
        }
        m |= self.touch.nav | std::mem::take(&mut self.pending_nav);
        self.menu_pressed = self.nav_repeat.pressed(m, get_frame_time());
    }
    pub fn press_nav(&mut self, bit: u32) {
        self.pending_nav |= bit;
    }
    pub fn clear_macros(&mut self) {
        for q in self.touch.macro_q.iter_mut() {
            q.clear();
        }
    }
    pub fn pressed(&self, a: u32) -> bool {
        self.menu_pressed & a != 0
    }
    /// Fighting input bits for a human player slot (0/1). `duo` = two humans share the keyboard.
    pub fn player_bits(&mut self, slot: usize, duo: bool) -> u32 {
        let mut b = kb_bits(&self.keys, slot, !duo);
        if let Some(p) = self.pad_info.get(slot) {
            b |= p.bits;
        }
        if slot == 0 {
            b |= self.touch.bits;
        }
        if let Some(m) = self.touch.macro_q[slot.min(1)].pop_front() {
            b |= m;
        }
        b
    }
    pub fn map_simple(&mut self, slot: usize, bits: u32, facing: f32) -> u32 {
        let slot = slot.min(1);
        let enabled = self.simple_enabled[slot];
        self.simple_mappers[slot].map(bits, facing, enabled)
    }
    pub fn rumble(&mut self, slot: usize, strong: f32, weak: f32, ms: u32) {
        if slot < self.pad_info.len() {
            if let Some((strong, weak)) = super::rumble::scaled(super::rumble::enabled(), strong, weak) {
                self.pads.rumble(slot, strong, weak, ms);
            }
        }
    }
}
