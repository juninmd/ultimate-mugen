use ume_engine::input::k;

pub const COMBO_WINDOW: u32 = 50;
pub const COMBO_SEQUENCE: [u32; 5] = [k::X, k::Y, k::A, k::B, k::D2];

#[derive(Clone, Copy, Debug)]
pub struct Mapper {
    prev: u32,
    latched_special: Option<u32>,
    latched_combo: Option<u32>,
    step: usize,
    since_press: u32,
}

impl Default for Mapper {
    fn default() -> Self {
        Mapper {
            prev: 0,
            latched_special: None,
            latched_combo: None,
            step: 0,
            since_press: COMBO_WINDOW + 1,
        }
    }
}

impl Mapper {
    pub fn map(&mut self, bits: u32, facing: f32, enabled: bool) -> u32 {
        let fresh = bits & !self.prev;
        self.prev = bits;
        if !enabled {
            self.latched_special = None;
            self.latched_combo = None;
            self.step = 0;
            return bits;
        }
        self.since_press = self.since_press.saturating_add(1);
        let forward = if facing >= 0.0 { k::R } else { k::L };
        let back = if facing >= 0.0 { k::L } else { k::R };
        if bits & k::D2 == 0 {
            self.latched_special = None;
        } else if fresh & k::D2 != 0 {
            self.latched_special = Some(if bits & k::D != 0 {
                k::D2 | k::W
            } else if bits & forward != 0 {
                k::W
            } else if bits & back != 0 {
                k::E
            } else {
                k::D2
            });
        }
        if bits & k::X == 0 {
            self.latched_combo = None;
        } else if fresh & k::X != 0
            && bits
                & (k::U
                    | k::D
                    | k::L
                    | k::R
                    | k::Y
                    | k::Z
                    | k::A
                    | k::B
                    | k::C
                    | k::D2
                    | k::W
                    | k::E)
                == 0
        {
            if self.since_press > COMBO_WINDOW {
                self.step = 0;
            }
            self.latched_combo = Some(COMBO_SEQUENCE[self.step % COMBO_SEQUENCE.len()]);
            self.step = (self.step + 1) % COMBO_SEQUENCE.len();
            self.since_press = 0;
        }
        let mut out = bits;
        if let Some(special) = self.latched_special {
            out = (out & !(k::D2 | k::W | k::E | k::L | k::R | k::D)) | special;
        }
        if let Some(combo) = self.latched_combo {
            if out & k::X != 0 {
                out = (out & !k::X) | combo;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tap(m: &mut Mapper, bits: u32) -> u32 {
        let out = m.map(bits, 1.0, true);
        m.map(0, 1.0, true);
        out
    }

    #[test]
    fn disabled_is_exactly_the_classic_scheme() {
        let mut m = Mapper::default();
        for bits in [0, k::R | k::D2, k::X, k::D | k::X, k::D2 | k::W] {
            assert_eq!(m.map(bits, 1.0, false), bits);
        }
    }

    #[test]
    fn direction_picks_the_special_variant() {
        let mut m = Mapper::default();
        assert_eq!(tap(&mut m, k::D2), k::D2);
        assert_eq!(tap(&mut m, k::R | k::D2), k::W);
        assert_eq!(tap(&mut m, k::L | k::D2), k::E);
        assert_eq!(tap(&mut m, k::D | k::D2), k::D2 | k::W);
        assert_eq!(m.map(k::L | k::D2, -1.0, true), k::W);
    }

    #[test]
    fn special_variant_latches_until_release() {
        let mut m = Mapper::default();
        assert_eq!(m.map(k::R | k::D2, 1.0, true), k::W);
        assert_eq!(m.map(k::D2, 1.0, true), k::W);
        assert_eq!(m.map(k::L | k::D2, 1.0, true), k::W);
        assert_eq!(m.map(0, 1.0, true), 0);
        assert_eq!(m.map(k::L | k::D2, 1.0, true), k::E);
    }

    #[test]
    fn repeated_light_punch_walks_the_auto_combo() {
        let mut m = Mapper::default();
        let seen: Vec<u32> = (0..6).map(|_| tap(&mut m, k::X)).collect();
        assert_eq!(seen, vec![k::X, k::Y, k::A, k::B, k::D2, k::X]);
    }

    #[test]
    fn auto_combo_resets_after_the_window() {
        let mut m = Mapper::default();
        assert_eq!(tap(&mut m, k::X), k::X);
        assert_eq!(tap(&mut m, k::X), k::Y);
        for _ in 0..COMBO_WINDOW {
            m.map(0, 1.0, true);
        }
        assert_eq!(tap(&mut m, k::X), k::X);
    }

    #[test]
    fn directional_attacks_are_not_auto_combo() {
        let mut m = Mapper::default();
        assert_eq!(tap(&mut m, k::X), k::X);
        assert_eq!(tap(&mut m, k::R | k::X), k::R | k::X);
        assert_eq!(tap(&mut m, k::D | k::X), k::D | k::X);
    }

    #[test]
    fn held_combo_button_keeps_its_latched_bit() {
        let mut m = Mapper::default();
        assert_eq!(tap(&mut m, k::X), k::X);
        assert_eq!(m.map(k::X, 1.0, true), k::Y);
        assert_eq!(m.map(k::X, 1.0, true), k::Y);
    }
}
